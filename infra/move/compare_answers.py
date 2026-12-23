#!/usr/bin/env python3
import argparse
import base64
import csv
import hashlib
import io
import json
import os
import re
import secrets
import shlex
import subprocess
import sys
import threading
import urllib.error
import urllib.parse
import urllib.request
import uuid
from collections import Counter, OrderedDict
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime
from decimal import Decimal
from pathlib import Path

CALLBACK = "https://accounts.mts241alikhlash.sch.id/oauth/callback"
HERE = Path(__file__).resolve().parent
SERVICES = OrderedDict([
    ("identity", (3000, 3000)), ("academic", (3200, 3200)), ("student", (3900, 3900)), ("hr", (3800, 3800)),
    ("presence", (3400, 3400)), ("inventory", (3300, 3300)), ("portal", (3600, 3600)), ("admission", (3700, 3700)),
    ("assessment", (4000, 4000)), ("exam", (4100, 4100)), ("finance", (4200, 4200)), ("correspondence", (4300, 4400)),
])
CLASSES = ("status", "shape", "value", "order", "failed", "refused", "accepted", "same")
NUMBER = re.compile(r"-?(0|[1-9]\d*)(\.\d+)?$")
LISTS = ("items", "data", "rows")
MOMENT = re.compile(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?(Z|[+-]\d\d:\d\d)$")


def moment(text):
    match = MOMENT.match(text)
    if not match:
        return None
    fraction = (match.group(1) or ".0")[1:7].ljust(6, "0")
    zone = "+0000" if match.group(2) == "Z" else match.group(2).replace(":", "")
    return datetime.strptime("{}.{}{}".format(text[:19], fraction, zone), "%Y-%m-%dT%H:%M:%S.%f%z")


def number(value):
    if isinstance(value, bool) or value is None:
        return None
    if isinstance(value, (int, float, Decimal)):
        return Decimal(str(value))
    if isinstance(value, str) and NUMBER.match(value):
        return Decimal(value)
    return None


def unsigned(text):
    return text.split("?", 1)[0] if re.match(r"https?://.*[?&]X-Amz-Signature=", text) else text


def same_leaf(old, new):
    if type(old) is type(new) and old == new:
        return True
    a, b = number(old), number(new)
    if a is not None and b is not None and (
            not (isinstance(old, str) and isinstance(new, str)) or "." in old or "." in new):
        return a == b
    if isinstance(old, str) and isinstance(new, str):
        first, second = moment(old), moment(new)
        return first == second if first and second else unsigned(old) == unsigned(new)
    return False


def renamed(value, names):
    if isinstance(value, dict):
        return {names.get(key, key): renamed(item, names) for key, item in value.items()}
    if isinstance(value, list):
        return [renamed(item, names) for item in value]
    return value


def plain(value):
    if isinstance(value, dict):
        return tuple((key, plain(value[key])) for key in sorted(value))
    if isinstance(value, list):
        return tuple(plain(item) for item in value)
    as_number = number(value)
    if as_number is not None and (not isinstance(value, str) or "." in value):
        return "n", str(as_number.normalize())
    if isinstance(value, str):
        return "s", str(moment(value) or unsigned(value))
    return "x", str(value)


def differences(old, new, path=""):
    if isinstance(old, dict) and isinstance(new, dict):
        found = [("shape", (path + "." + key).lstrip("."), old.get(key), new.get(key))
                 for key in sorted(set(old) ^ set(new))]
        for key in sorted(set(old) & set(new)):
            found += differences(old[key], new[key], (path + "." + key).lstrip("."))
        return found
    if isinstance(old, list) and isinstance(new, list):
        inside = path + "[]"
        if len(old) != len(new):
            return [("value", inside, len(old), len(new))]
        found = [item for a, b in zip(old, new) for item in differences(a, b, inside)]
        if found and sorted(map(repr, map(plain, old))) == sorted(map(repr, map(plain, new))):
            return [("order", inside, None, None)]
        return found
    if isinstance(old, (dict, list)) or isinstance(new, (dict, list)):
        return [("shape", path, old, new)]
    return [] if same_leaf(old, new) else [("value", path, old, new)]


class Accepted:
    def __init__(self, data):
        self.renamed = data["renamed"]
        self.entries = data["differences"]
        self.used = set()
        for entry in self.entries:
            for field in ("class", "reason"):
                if not entry.get(field):
                    sys.exit("accepted.json: {} {} has no {}".format(entry.get("endpoint"), entry.get("path"), field))

    def takes(self, endpoint, kind, path):
        hits = [n for n, entry in enumerate(self.entries)
                if (entry["endpoint"], entry["class"], entry["path"]) == (endpoint, kind, path)]
        self.used.update(hits)
        return bool(hits)

    def unused(self, asked):
        return [entry for n, entry in enumerate(self.entries) if n not in self.used and entry["endpoint"] in asked]


def empty(answer):
    _, kind, body = answer[:3]
    if kind == "text/csv":
        return len(body.strip().splitlines()) < 2
    if kind != "application/json" or not body:
        return not body
    value = json.loads(body.decode())
    if isinstance(value, dict) and "data" in value:
        value = value["data"]
    if isinstance(value, dict):
        value = next((value[key] for key in LISTS if isinstance(value.get(key), list)), value)
    return value in (None, "", [], {})


def judge(endpoint, old, new, accepted):
    if old[0] == new[0] and (old[0] in (0, 401, 429) or old[0] >= 500):
        return "failed", []
    if old[0] == new[0] and old[0] >= 400:
        return "refused", []
    if old[0] != new[0]:
        found = [("status", "status", old[0], new[0])]
    elif old[1] != new[1]:
        found = [("shape", "content type", old[1], new[1])]
    elif old[1] == "application/json" and old[2] and new[2]:
        found = differences(renamed(json.loads(old[2].decode(), parse_float=Decimal), accepted.renamed),
                            renamed(json.loads(new[2].decode(), parse_float=Decimal), accepted.renamed))
    elif empty(old) != empty(new):
        found = [("shape", "content", *("empty" if empty(side) else "filled" for side in (old, new)))]
    else:
        found = []
    left = [item for item in found if not accepted.takes(endpoint, item[0], item[1])]
    if left:
        return min((item[0] for item in left), key=CLASSES.index), left
    return ("accepted" if found else "same"), found


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *_):
        return None


class System:
    def __init__(self, pattern, side, accounts):
        self.pattern, self.side, self.accounts = pattern, side, accounts
        self.field = ("identifier", "login")[side]
        self.service_token = os.environ.get(("OLD_SERVICE_TOKEN", "NEW_SERVICE_TOKEN")[side], "")
        self.tokens, self.lock = {}, threading.Lock()
        self.opener = urllib.request.build_opener(NoRedirect)

    def address(self, service):
        return self.pattern.format(service=service, port=SERVICES[service][self.side]).rstrip("/")

    def send(self, request):
        try:
            with self.opener.open(request, timeout=60) as answer:
                return answer.status, answer.headers.get_content_type(), answer.read(), answer.headers
        except urllib.error.HTTPError as error:
            with error:
                return error.code, error.headers.get_content_type(), error.read(), error.headers
        except OSError:
            return 0, "", b"", {}

    def login(self, role):
        account, base = self.accounts[role], self.address("identity")
        origin = "https://" + urllib.parse.urlsplit(base).netloc
        verifier = secrets.token_urlsafe(48)
        challenge = base64.urlsafe_b64encode(hashlib.sha256(verifier.encode()).digest()).decode().rstrip("=")

        def step(number, wanted, path, body=None, cookie=""):
            status, _, answer, headers = self.send(urllib.request.Request(
                base + path, None if body is None else json.dumps(body).encode(),
                {"Content-Type": "application/json", "Origin": origin, "Cookie": cookie}))
            if status != wanted:
                sys.exit("{}: login as {} failed with {} at step {} of 3".format(
                    "new" if self.side else "old", role, status, number))
            return answer, headers

        _, headers = step(1, 204, "/sso/login", {self.field: account["login"], "password": account["password"]})
        _, headers = step(2, 302, "/sso/authorize?" + urllib.parse.urlencode({
            "app": "account", "redirect_uri": CALLBACK, "code_challenge": challenge, "code_challenge_method": "S256",
            "state": "rehearsal-of-the-move"}), cookie=(headers["Set-Cookie"] or "").split(";")[0])
        code = urllib.parse.parse_qs(urllib.parse.urlsplit(headers["Location"] or "").query).get("code", [""])[0]
        answer, _ = step(3, 200, "/sso/exchange", {"code": code, "code_verifier": verifier, "redirect_uri": CALLBACK})
        found = json.loads(answer.decode())
        return found.get("data", found)["accessToken"]

    def token(self, role, expired=None):
        with self.lock:
            if self.tokens.get(role) in (None, expired):
                self.tokens[role] = self.login(role)
            return self.tokens[role]

    def get(self, service, path, role):
        def ask(**headers):
            return self.send(urllib.request.Request(self.address(service) + path, headers=headers))

        token = self.token(role)
        answer = ask(Authorization="Bearer " + token)
        if answer[0] == 401 and self.service_token:
            answer = ask(**{"x-provisioning-token": self.service_token})
        if answer[0] == 401:
            answer = ask(Authorization="Bearer " + self.token(role, token))
        return answer


def parameters(document, path):
    operation = document["paths"][path]["get"]
    found = operation.get("parameters", []) + document["paths"][path].get("parameters", [])
    found = [document["components"]["parameters"][p["$ref"].split("/")[-1]] if "$ref" in p else p for p in found]
    return [p["name"] for p in found if p["in"] == "query" and p.get("required")]


def shared_endpoints(old_folder, new_folder, only=None):
    found = []
    for service in SERVICES:
        if only and service != only:
            continue
        old, new = (json.loads((Path(folder) / service / "openapi.json").read_text()) for folder in (old_folder, new_folder))
        by_shape = {re.sub(r"\{[^}]+\}", "{}", path): path for path, item in new["paths"].items() if "get" in item}
        for path, item in old["paths"].items():
            same = by_shape.get(re.sub(r"\{[^}]+\}", "{}", path))
            if "get" not in item or not same or path == "/health":
                continue
            query = sorted(set(parameters(old, path)) | set(parameters(new, same)))
            found.append((service, path, re.findall(r"\{([^}]+)\}", path), query))
    return found


class Values:
    def __init__(self, samples, prefix, database, endpoints, old):
        self.parameters, self.endpoints = samples["parameters"], samples["endpoints"]
        self.prefix, self.database, self.old = shlex.split(prefix), database, old
        self.known = {(service, path): (names, query) for service, path, names, query in endpoints}
        self.rows, self.lists, self.lock = {}, {}, threading.RLock()

    def sources(self, service, path):
        names, query = self.known[(service, path)]
        needed, found = set(names + query), []
        own = self.endpoints.get("{} {}".format(service, path))
        entries = [(set(own["names"]), own)] if own else []
        entries += sorted(((set(key.split(",")), entry) for key, entry in self.parameters.items()),
                          key=lambda item: -len(item[0]))
        for covered, entry in entries:
            if covered <= needed:
                found.append(entry)
                needed -= covered
        listed = path.split("/{")[0]
        if needed and needed <= set(names[:1]) and (service, listed) in self.known:
            found.append(listed)
            needed = set()
        return found, sorted(needed)

    def query(self, entry, user):
        sql = entry["sql"].replace(":user", "'{}'".format(uuid.UUID(user)))
        with self.lock:
            if sql not in self.rows:
                done = subprocess.run(
                    self.prefix + ["psql", "-X", "-q", "-v", "ON_ERROR_STOP=1", "-v", "VERBOSITY=terse", "--csv", "-d",
                                   self.database.format(database=entry["database"])],
                    input=sql.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                if done.returncode:
                    sys.exit("samples.json: {}".format(done.stderr.decode()))
                self.rows[sql] = list(csv.DictReader(io.StringIO(done.stdout.decode())))
            return self.rows[sql]

    def listed(self, service, path, name, role, first):
        asker = role if "/me" in path else first
        with self.lock:
            if (service, path, name, asker) not in self.lists:
                requests, _ = self.requests(service, path, asker, first)
                found = []
                for request in requests[:1]:
                    status, kind, body, _ = self.old.get(service, request, asker)
                    if status == 200 and kind == "application/json":
                        found = rows_of(json.loads(body.decode()))
                self.lists[(service, path, name, asker)] = [
                    {name: str(row.get(name) or row.get("id"))} for row in found if row.get(name) or row.get("id")][:3]
            return self.lists[(service, path, name, asker)]

    def requests(self, service, path, role, first):
        names, query = self.known[(service, path)]
        sources, missing = self.sources(service, path)
        if missing:
            return [], "no source for {}".format(", ".join(missing))
        found = []
        for source in sources:
            rows = self.listed(service, source, names[0], role, first) if isinstance(source, str) else self.query(
                source, self.old.accounts[role]["userId"])
            if not rows:
                return [], "no value for {}".format(", ".join(names + query))
            found.append(rows)
        result = []
        for n in range(max([len(rows) for rows in found] or [1])):
            values = {}
            for rows in found:
                values.update(rows[n % len(rows)])
            request = re.sub(r"\{([^}]+)\}", lambda m: urllib.parse.quote(values[m.group(1)], safe=""), path)
            if query:
                request += "?" + urllib.parse.urlencode([(name, values[name]) for name in query])
            if request not in result:
                result.append(request)
        return result, None


def rows_of(body):
    for candidate in (body, body.get("data") if isinstance(body, dict) else None):
        if isinstance(candidate, list):
            return [row for row in candidate if isinstance(row, dict)]
        if isinstance(candidate, dict):
            for key in LISTS:
                if isinstance(candidate.get(key), list):
                    return [row for row in candidate[key] if isinstance(row, dict)]
    return []


def main():
    ap = argparse.ArgumentParser(description="Ask both systems the same questions and compare the answers")
    ap.add_argument("--old-contracts", required=True)
    ap.add_argument("--new-contracts", required=True)
    ap.add_argument("--old", required=True, metavar="URL", help="with {service} and {port}")
    ap.add_argument("--new", required=True, metavar="URL")
    ap.add_argument("--old-twice", action="store_true", help="the old system stands on both sides")
    ap.add_argument("--accounts", required=True, type=Path, help="JSON: role to login, password and userId")
    ap.add_argument("--pg", required=True, help="command before psql, for the SQL in samples.json")
    ap.add_argument("--old-database", default="{database}")
    ap.add_argument("--only", choices=list(SERVICES))
    ap.add_argument("--show", metavar="ENDPOINT", help="print one difference of '<service> <path>' and save nothing")
    ap.add_argument("--samples", type=Path, default=HERE / "samples.json")
    ap.add_argument("--accepted", type=Path, default=HERE / "accepted.json")
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    if not args.show and not args.out:
        ap.error("--out is needed")

    accounts = json.loads(args.accounts.read_text(), object_pairs_hook=OrderedDict)
    accepted = Accepted(json.loads(args.accepted.read_text()))
    old = System(args.old, 0, accounts)
    new = System(args.new, 0 if args.old_twice else 1, accounts)
    endpoints = shared_endpoints(args.old_contracts, args.new_contracts)
    values = Values(json.loads(args.samples.read_text()), args.pg, args.old_database, endpoints, old)
    first = next(iter(accounts))
    chosen = [(service, path) for service, path, _, _ in endpoints
              if (not args.only or service == args.only) and (not args.show or args.show == service + " " + path)]
    if not chosen:
        sys.exit("no such endpoint in both contracts")

    def ask(job):
        service, path, role = job
        name = service + " " + path
        requests, reason = values.requests(service, path, role, first)
        found = []
        for request in requests:
            answers = [system.get(service, request, role) for system in (old, new)]
            verdict, items = judge(name, *answers, accepted)
            shown = [not empty(answer) for answer in answers if answer[0] == 200]
            found.append((verdict, request, items, shown))
        return job, found, reason

    jobs = [(service, path, role) for service, path in chosen for role in accounts]
    counts, not_asked, content = Counter(), OrderedDict(), {}
    with ThreadPoolExecutor(max_workers=4) as pool:
        for (service, path, role), found, reason in pool.map(ask, jobs):
            if reason:
                not_asked.setdefault((service, path, reason), []).append(role)
            for verdict, request, items, shown in found:
                counts[(service, path, role, verdict)] += 1
                content.setdefault(service + " " + path, []).extend(shown)
                if args.show and verdict not in ("same", "accepted", "failed", "refused"):
                    kind, where, before, after = items[0]
                    print("{} as {}\n{} at {}\nold: {}\nnew: {}".format(request, role, kind, where, before, after))
                    return

    asked = set(content)
    nothing_shown = sorted(name for name in asked if not content[name])
    both_empty = sorted(name for name in asked if content[name] and not any(content[name]))
    unused = accepted.unused(asked)
    totals = Counter()
    for (_, _, _, verdict), count in counts.items():
        totals[verdict] += count
    if args.show:
        print("no difference")
        return
    args.out.write_text(json.dumps({
        "results": [{"service": s, "endpoint": p, "role": r, "class": c, "count": n}
                    for (s, p, r, c), n in sorted(counts.items())],
        "notAsked": [{"service": s, "endpoint": p, "roles": roles, "reason": reason}
                     for (s, p, reason), roles in not_asked.items()],
        "nothingShown": nothing_shown, "emptyOnBothSides": both_empty, "unusedAccepted": unused}, indent=1) + "\n")
    print("{} of {} endpoints asked".format(len(asked), len(chosen)))
    print(", ".join("{} {}".format(verdict, totals[verdict]) for verdict in CLASSES if totals[verdict]))
    for name in sorted({service + " " + path for service, path, _, verdict in counts if verdict == "failed"}):
        print("failed on both sides, nothing was compared: " + name)
    for name in nothing_shown:
        print("nobody got an answer with content: " + name)
    for name in both_empty:
        print("empty on both sides: " + name)
    for entry in unused:
        print("accepted.json matches nothing: {} {}".format(entry["endpoint"], entry["path"]))
    if any(totals[verdict] for verdict in ("status", "shape", "value", "order")):
        sys.exit(1)


if __name__ == "__main__":
    main()
