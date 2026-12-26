#!/usr/bin/env python3
import argparse
import base64
import json
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEV = ROOT.name == "241-apps-dev"
CLASSES = {
    "copied": r"DATABASE_URL|S3_(?!SIGNED_URL_TTL$)\w+|RDM_BASE_URL|RDM_CREDENTIAL_KEY"
    r"|EXAM_ACCESS_CODE_SECRET|GOOGLE_(?!OAUTH_REDIRECT_ALLOWLIST$)\w+|RESEND_\w+",
    "random": r"JWT_SECRET|PROVISIONING_SERVICE_TOKEN",
    "service": r"[A-Z]+_SERVICE_URL",
    "hosts": r"SSO_APPS|SSO_ACCOUNTS_ORIGIN|FRONTEND_URL|PORTAL_BASE_URL|GOOGLE_OAUTH_REDIRECT_ALLOWLIST",
    "fixed": r"NODE_ENV|COOKIE_SECURE|TRUST_PROXY|ENABLE_BACKGROUND_JOBS|SCHOOL_TIME_ZONE",
    "default": r"PORT|DB_\w+|\w+_TIMEOUT|\w+_CACHE_\w+|\w*THROTTLE\w*|REGISTER_RATE_\w+"
    r"|IDENTITY_MAX_CONCURRENT_REQUESTS|JWT_\w+_EXPIRATION|SESSION_ABSOLUTE_TTL|PASSWORD_HASH_CONCURRENCY"
    r"|BACKGROUND_JOB_INTERVAL|S3_SIGNED_URL_TTL|PORTAL_DIST_PATH|TOKIO_WORKER_THREADS|RUST_LOG",
    "never": r"SEED_ADMIN_PASSWORD|SEED_ADMIN_RESET",
}
OPTIONAL = {
    "GOOGLE_HOSTED_DOMAIN",
    "GOOGLE_SIGNUP_ENABLED",
    "RESEND_API_KEY",
    "RESEND_FROM_EMAIL",
    "S3_REGION",
}
FIXED = {
    "NODE_ENV": "production",
    "COOKIE_SECURE": "true",
    "TRUST_PROXY": "3",
    "ENABLE_BACKGROUND_JOBS": "true",
    "SCHOOL_TIME_ZONE": "Asia/Jakarta",
}
TOKEN = "PROVISIONING_SERVICE_TOKEN"


class Refused(Exception):
    pass


def classes_of(name):
    return [kind for kind, pattern in CLASSES.items() if re.fullmatch(pattern, name)]


def example(service):
    text = (ROOT / "services" / (service + "-service") / ".env.example").read_text(encoding="utf-8")
    return dict(re.findall(r"^(?:# *)?([A-Z][A-Z0-9_]*)=(.*)$", text, re.M))


def live_services():
    text = (ROOT / "infra/compose/compose.yaml").read_text(encoding="utf-8")
    blocks = re.findall(r"^  ([a-z]+)-service:\n((?:    .*\n)*)", text, re.M)
    return [service for service, block in blocks if DEV or "profiles: [dev]" not in block]


def parse(raw):
    if raw[:1] in ("'", '"'):
        found = re.fullmatch(r"(['\"])(.*?)\1\s*(?:#.*)?", raw)
        if not found or "\\'" in raw or (raw[0] == '"' and re.search(r"[\\$]", found.group(2))):
            return None
        return found.group(2)
    value = re.sub(r"(^|\s+)#.*", "", raw).strip()
    return None if "$" in value else value


def read(path):
    values = {}
    if not path.is_file():
        return values
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        found = re.fullmatch(r"\s*(?:export\s+)?([A-Za-z_]\w*)\s*=\s*(.*?)\s*", line)
        if not found:
            raise Refused("%s line %d is not NAME=value" % (path.name, number))
        value = parse(found.group(2))
        if value is None:
            raise Refused(
                "%s: the value of %s has a quote, a $ or a backslash that Compose may change; "
                "put the real value between single quotes" % (path.name, found.group(1))
            )
        values[found.group(1)] = value
    return {name: value for name, value in values.items() if value}


def quote(name, value):
    if re.fullmatch(r"[\w./:@%+=,?&~-]+", value, re.A):
        return value
    if "'" in value or value.endswith("\\"):
        raise Refused("the value of %s has a single quote or ends with a backslash; Compose cannot read it" % name)
    return "'%s'" % value


def random_value():
    return base64.urlsafe_b64encode(os.urandom(48)).decode()


def sso_apps():
    text = (ROOT / "services/identity-service/catalog/module_apps.json").read_text(encoding="utf-8")
    return {app["key"] for app in json.loads(text)["ssoApps"]}


def from_hosts(name, service):
    apps = json.loads((ROOT / "infra/hosts.json").read_text(encoding="utf-8"))["apps"]
    site = "dev" if DEV else "host"
    origins = {app: "https://" + entry[site] for app, entry in apps.items() if site in entry}
    if name == "SSO_APPS":
        return ",".join("%s=%s/oauth/callback" % pair for pair in origins.items() if pair[0] in sso_apps())
    if name == "SSO_ACCOUNTS_ORIGIN":
        return origins["account"]
    if name == "PORTAL_BASE_URL":
        return origins["portal"]
    if name == "FRONTEND_URL" and service != "identity":
        return origins[service]
    return ",".join(origins.values())


def derive(kind, name, service):
    if kind == "fixed":
        return FIXED[name]
    if kind == "hosts":
        return from_hosts(name, service)
    target = name[: -len("_SERVICE_URL")].lower()
    return "http://%s-service:%s" % (target, example(target)["PORT"])


def compare(value, before):
    if before is None:
        return "derived, not set before"
    same = sorted(value.split(",")) == sorted(before.split(","))
    return "derived, same as before" if same else "derived, different"


def settings(service, old, new, token, without):
    rows = []
    names = list(example(service))
    names += [name for name in ["NODE_ENV"] if name not in names]
    for name in names:
        kind = classes_of(name)[0]
        before = old.get(name, new.get(name))
        if kind == "copied":
            value = before.split("?")[0] if name == "DATABASE_URL" and before else before
            if name in without:
                rows.append((name, "left out", None))
            elif value:
                state = "kept" if name not in old else "copied"
                if state == "copied" and new.get(name, value) != value:
                    state = "copied, replaces another value"
                rows.append((name, state, value))
            else:
                rows.append((name, "default" if name in OPTIONAL else "MISSING", None))
        elif kind == "random":
            kept = token if name == TOKEN else new.get(name)
            rows.append((name, "kept" if kept else "new", kept or random_value()))
        elif kind == "default":
            if DEV and name == "DB_MAX_CONNECTIONS" and name not in new:
                rows.append((name, "set for the dev site", "2"))
                continue
            state = "kept" if name in new else "default, old value not copied" if name in old else "default"
            rows.append((name, state, new.get(name)))
        elif kind == "never":
            rows += [(name, "dropped", None)] if before else []
        else:
            value = derive(kind, name, service)
            rows.append((name, compare(value, before), value))
    rows += [(name, "dropped", None) for name in sorted({**old, **new}) if name not in names]
    return rows


def write(folder, files):
    folder.mkdir(parents=True, exist_ok=True)
    is_root = os.geteuid() == 0
    if is_root:
        shutil.chown(str(folder), "root", "deploy")
    folder.chmod(0o750)
    temporary = {}
    try:
        for name, text in files.items():
            handle, path = tempfile.mkstemp(dir=str(folder), prefix="." + name)
            temporary[name] = path
            with os.fdopen(handle, "w", encoding="utf-8") as file:
                file.write(text)
            if is_root:
                shutil.chown(path, "root", "deploy")
            os.chmod(path, 0o640)
        for name in files:
            os.replace(temporary.pop(name), str(folder / name))
    finally:
        for path in temporary.values():
            os.unlink(path)


def run(options):
    live = live_services()
    services = options.services.split(",") if options.services else live
    without = set(filter(None, options.without.split(",")))
    for service in services:
        if service not in live:
            raise Refused("%s is not a service of infra/compose/compose.yaml" % service)
    for name in sorted(without):
        if classes_of(name) != ["copied"] or not any(name in example(service) for service in services):
            raise Refused("--without: %s is not a copied name of these services" % name)
    if options.old and not options.old.is_dir():
        raise Refused("the folder in --old does not exist")

    new = {service: read(options.new / (service + "-service.env")) for service in live}
    tokens = {values[TOKEN] for values in new.values() if TOKEN in values}
    if len(tokens) > 1:
        raise Refused("the files in --new have different values of %s; make them the same first" % TOKEN)
    token = tokens.pop() if tokens else None
    state_of_token = "kept" if token else "new"
    token = token or random_value()

    files = {}
    missing = False
    for service in services:
        old = read(options.old / (service + "-service.env")) if options.old else {}
        rows = settings(service, old, new[service], token, without)
        name = service + "-service.env"
        print(name)
        for key, state, _ in rows:
            print("  %-36s %s" % (key, state_of_token if key == TOKEN else state))
            missing = missing or state == "MISSING"
        print()
        files[name] = "".join("%s=%s\n" % (key, quote(key, value)) for key, _, value in rows if value)
    if missing:
        raise Refused("names with MISSING need a value in the old file or a place in --without; nothing was written")
    if options.check:
        print("check only; nothing was written")
    else:
        write(options.new, files)


def main(arguments=None):
    parser = argparse.ArgumentParser(description="Write the settings files of the services. Prints names, never values.")
    parser.add_argument("--old", type=Path, help="folder with the settings files to copy from")
    parser.add_argument("--new", type=Path, required=True, help="folder to write")
    parser.add_argument("--services", default="", help="comma-separated; default: all live services")
    parser.add_argument("--without", default="", help="comma-separated names that production does not use")
    parser.add_argument("--check", action="store_true", help="show the states and write nothing")
    try:
        run(parser.parse_args(arguments))
    except Refused as problem:
        sys.exit("write-env: %s" % problem)


if __name__ == "__main__":
    main()
