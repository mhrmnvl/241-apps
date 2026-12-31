import contextlib
import importlib.util
import io
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "infra/scripts/write-env.py"
SECRET = "made-up"
OPTIONAL = ["GOOGLE_HOSTED_DOMAIN", "GOOGLE_SIGNUP_ENABLED", "RESEND_API_KEY", "RESEND_FROM_EMAIL", "S3_REGION"]
LIVE = [
    "academic", "admission", "assessment", "correspondence", "employee", "exam",
    "finance", "identity", "inventory", "portal", "presence", "student",
]
DEV_ONLY = ["counseling", "library"]
OLD = {
    "DATABASE_URL": '"postgresql://mts241:%s-p%%40ss%%3F%%2F%%24@10.0.0.5:5432/{service}?sslmode=disable"' % SECRET,
    "DIRECT_URL": "made-up-direct",
    "JWT_SECRET": "made-up-old-login-secret",
    "PROVISIONING_SERVICE_TOKEN": "made-up-old-token",
    "SEED_ADMIN_PASSWORD": "made-up-admin",
    "S3_ENDPOINT": "http://made-up-storage:9000",
    "S3_PUBLIC_ENDPOINT": "https://made-up-storage.example.test",
    "S3_REGION": "made-up-region",
    "S3_BUCKET": "made-up-bucket",
    "S3_ACCESS_KEY_ID": "made-up-key-id",
    "S3_SECRET_ACCESS_KEY": "'made-up $ecret # \\ \"key'",
    "THROTTLE_TTL": "77000",
    "RDM_BASE_URL": "http://made-up-rdm  # comment",
    "RDM_CREDENTIAL_KEY": "made-up-rdm-key=",
    "EXAM_ACCESS_CODE_SECRET": "made-up-exam-secret",
    "GOOGLE_CLIENT_ID": "made-up-google-id",
    "GOOGLE_CLIENT_SECRET": "made-up-google-secret",
    "GOOGLE_CALLBACK_URL": "https://accounts.mts241alikhlash.sch.id/auth/google/callback",
    "GOOGLE_OAUTH_SUCCESS_REDIRECT_URL": "https://made-up.example.test/oauth/callback",
    "GOOGLE_OAUTH_REDIRECT_ALLOWLIST": "https://made-up.example.test",
    "RESEND_API_KEY": "made-up-resend",
    "RESEND_FROM_EMAIL": "Sekolah <made-up@example.test>",
    "SSO_ACCOUNTS_ORIGIN": "https://accounts.mts241alikhlash.sch.id",
    "FRONTEND_URL": "https://made-up.example.test",
    "TRUST_PROXY": "3",
}

spec = importlib.util.spec_from_file_location("write_env", str(SCRIPT))
write_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(write_env)


def example_names(service):
    text = (ROOT / ("services/%s-service/.env.example" % service)).read_text()
    return re.findall(r"^(?:# *)?([A-Z][A-Z0-9_]*)=", text, re.M)


def plain(path):
    return dict(line.split("=", 1) for line in path.read_text().splitlines())


class WriteEnv(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, str(self.folder))
        self.old = self.folder / "old"
        self.new = self.folder / "new"
        self.old.mkdir()
        for service in LIVE:
            self.write_old(service)

    def write_old(self, service, **changes):
        values = dict(OLD, **changes)
        lines = [
            "%s=%s" % (name, value.replace("{service}", service))
            for name, value in values.items()
            if value is not None
        ]
        (self.old / (service + "-service.env")).write_text("# comment\n\n" + "\n".join(lines) + "\n")

    def run_script(self, *more, **options):
        arguments = ["--new", str(self.new)] + (["--old", str(self.old)] if options.get("old", True) else [])
        printed = io.StringIO()
        code = 0
        with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(printed):
            try:
                write_env.main(arguments + list(more))
            except SystemExit as stop:
                printed.write(str(stop.code))
                code = 1
        output = printed.getvalue()
        self.assertNotIn("made-up", output)
        for path in self.new.glob("*.env"):
            for name in ("JWT_SECRET", "PROVISIONING_SERVICE_TOKEN"):
                self.assertNotIn(plain(path).get(name, "no such value"), output)
        self.output = output
        return code

    def values(self, service):
        return plain(self.new / (service + "-service.env"))

    def states(self, service):
        block = self.output.split(service + "-service.env\n")[1].split("\n\n")[0]
        return dict(re.findall(r"^  (\w+)  +(.+)$", block, re.M))

    def test_every_name_belongs_to_exactly_one_class(self):
        for folder in sorted((ROOT / "services").glob("*-service")):
            for name in example_names(folder.name[: -len("-service")]):
                self.assertEqual(len(write_env.classes_of(name)), 1, name)

    def test_the_values_of_the_table(self):
        self.assertEqual(self.run_script(), 0, self.output)
        self.assertEqual(sorted(path.name for path in self.new.iterdir()), [name + "-service.env" for name in LIVE])
        identity = self.values("identity")
        self.assertEqual(identity["DATABASE_URL"], "postgresql://mts241:made-up-p%40ss%3F%2F%24@10.0.0.5:5432/identity")
        self.assertEqual(identity["S3_SECRET_ACCESS_KEY"], OLD["S3_SECRET_ACCESS_KEY"])
        self.assertEqual(identity["RESEND_FROM_EMAIL"], "'Sekolah <made-up@example.test>'")
        self.assertEqual(self.values("assessment")["RDM_BASE_URL"], "http://made-up-rdm")
        self.assertEqual(self.values("assessment")["RDM_CREDENTIAL_KEY"], "made-up-rdm-key=")

        self.assertRegex(identity["JWT_SECRET"], r"^[A-Za-z0-9_-]{64}$")
        tokens = {self.values(name)["PROVISIONING_SERVICE_TOKEN"] for name in LIVE}
        self.assertEqual(len(tokens), 1)
        self.assertRegex(tokens.pop(), r"^[A-Za-z0-9_-]{64}$")
        self.assertEqual([name for name in LIVE if "JWT_SECRET" in self.values(name)], ["identity"])

        self.assertEqual(self.values("admission")["STUDENT_SERVICE_URL"], "http://student-service:3900")
        self.assertEqual(self.values("finance")["ADMISSION_SERVICE_URL"], "http://admission-service:3700")
        self.assertEqual(self.values("assessment")["PRESENCE_SERVICE_URL"], "http://presence-service:3400")

        hosts = json.loads((ROOT / "infra/hosts.json").read_text())["apps"]
        hosts = {name: app for name, app in hosts.items() if "host" in app}
        origins = sorted("https://" + app["host"] for app in hosts.values())
        self.assertEqual(sorted(identity["FRONTEND_URL"].split(",")), origins)
        self.assertEqual(sorted(identity["GOOGLE_OAUTH_REDIRECT_ALLOWLIST"].split(",")), origins)
        self.assertEqual(
            dict(entry.split("=", 1) for entry in identity["SSO_APPS"].split(",")),
            {name: "https://%s/oauth/callback" % app["host"] for name, app in hosts.items()},
        )
        self.assertEqual(identity["SSO_ACCOUNTS_ORIGIN"], "https://accounts.mts241alikhlash.sch.id")
        self.assertEqual(self.values("exam")["FRONTEND_URL"], "https://exam.mts241alikhlash.sch.id")
        self.assertEqual(self.values("portal")["PORTAL_BASE_URL"], "https://mts241alikhlash.sch.id")

        self.assertEqual({self.values(name)["NODE_ENV"] for name in LIVE}, {"production"})
        self.assertEqual({self.values(name)["SCHOOL_TIME_ZONE"] for name in LIVE}, {"Asia/Jakarta"})
        self.assertEqual([name for name in LIVE if self.values(name).get("TRUST_PROXY") == "3"], ["admission", "identity"])
        self.assertEqual([name for name in LIVE if self.values(name).get("COOKIE_SECURE") == "true"], ["presence"])
        self.assertEqual([name for name in LIVE if self.values(name).get("ENABLE_BACKGROUND_JOBS") == "true"], ["exam"])
        for name in LIVE:
            for absent in ("PORT", "RUST_LOG", "DB_MAX_CONNECTIONS", "THROTTLE_TTL", "SEED_ADMIN_PASSWORD", "DIRECT_URL"):
                self.assertNotIn(absent, self.values(name))
        self.assertEqual(stat.S_IMODE(self.new.stat().st_mode), 0o750)
        self.assertEqual(stat.S_IMODE((self.new / "identity-service.env").stat().st_mode), 0o640)

    def test_the_dev_site_has_its_own_addresses_and_few_connections(self):
        for service in DEV_ONLY:
            self.write_old(service)
        with mock.patch.object(write_env, "DEV", True):
            self.assertEqual(self.run_script(), 0, self.output)
        self.assertEqual(sorted(path.name for path in self.new.iterdir()), sorted(name + "-service.env" for name in LIVE + DEV_ONLY))
        identity = self.values("identity")
        self.assertEqual(identity["SSO_ACCOUNTS_ORIGIN"], "https://dev-accounts.mts241alikhlash.sch.id")
        self.assertEqual(self.values("portal")["PORTAL_BASE_URL"], "https://dev.mts241alikhlash.sch.id")
        for name in ("SSO_APPS", "FRONTEND_URL", "GOOGLE_OAUTH_REDIRECT_ALLOWLIST"):
            self.assertEqual(identity[name].count("https://"), len(re.findall(r"https://dev[-.]", identity[name])), name)
        self.assertIn("library=https://dev-library.mts241alikhlash.sch.id/oauth/callback", identity["SSO_APPS"])
        self.assertNotIn("games=", identity["SSO_APPS"])
        self.assertEqual({self.values(name)["DB_MAX_CONNECTIONS"] for name in LIVE}, {"2"})

    def test_a_service_of_the_dev_site_is_unknown_in_production(self):
        self.write_old("library")
        self.assertEqual(self.run_script("--services", "library"), 1)
        self.assertIn("library is not a service", self.output)

    def test_the_states(self):
        self.write_old("identity", GOOGLE_HOSTED_DOMAIN=None)
        self.run_script()
        states = self.states("identity")
        expected = {
            "DATABASE_URL": "copied",
            "JWT_SECRET": "new",
            "SSO_ACCOUNTS_ORIGIN": "derived, same as before",
            "TRUST_PROXY": "derived, same as before",
            "FRONTEND_URL": "derived, different",
            "PORT": "default",
            "THROTTLE_TTL": "default, old value not copied",
            "GOOGLE_HOSTED_DOMAIN": "default",
            "DIRECT_URL": "dropped",
            "SEED_ADMIN_PASSWORD": "dropped",
            "RDM_CREDENTIAL_KEY": "dropped",
        }
        self.assertEqual({name: states.get(name) for name in expected}, expected)

    def test_a_second_run_keeps_the_secrets(self):
        self.run_script()
        first = {name: self.values(name) for name in LIVE}
        self.assertEqual(self.run_script(), 0)
        self.assertEqual({name: self.values(name) for name in LIVE}, first)
        self.assertEqual(self.states("identity")["JWT_SECRET"], "kept")
        self.assertEqual(self.states("employee")["PROVISIONING_SERVICE_TOKEN"], "kept")

        (self.new / "employee-service.env").unlink()
        self.assertEqual(self.run_script("--services", "employee"), 0)
        self.assertEqual(self.values("employee"), first["employee"])

    def test_values_set_by_hand_stay_and_the_old_folder_is_not_needed_later(self):
        self.run_script()
        path = self.new / "employee-service.env"
        path.write_text(path.read_text() + "DB_MAX_CONNECTIONS=8\nMADE_UP=1\n")
        first = self.values("employee")
        self.assertEqual(self.run_script(old=False), 0, self.output)
        self.assertEqual(self.states("employee")["DB_MAX_CONNECTIONS"], "kept")
        self.assertEqual(self.states("employee")["DATABASE_URL"], "kept")
        self.assertEqual(self.states("employee")["MADE_UP"], "dropped")
        first.pop("MADE_UP")
        self.assertEqual(self.values("employee"), first)

    def test_a_copied_value_that_replaces_another_one_is_named(self):
        self.run_script()
        self.write_old("employee", DATABASE_URL="made-up-other")
        self.assertEqual(self.run_script(), 0)
        self.assertEqual(self.states("employee")["DATABASE_URL"], "copied, replaces another value")
        self.assertEqual(self.states("identity")["DATABASE_URL"], "copied")

    def test_different_tokens_stop_the_run(self):
        self.run_script()
        path = self.new / "employee-service.env"
        path.write_text(re.sub(r"(?m)^(PROVISIONING_SERVICE_TOKEN=).*", r"\1other", path.read_text()))
        self.assertEqual(self.run_script(), 1)
        self.assertIn("PROVISIONING_SERVICE_TOKEN", self.output)

    def test_every_copied_name_is_required(self):
        for service in LIVE:
            for name in example_names(service):
                if write_env.classes_of(name) != ["copied"]:
                    continue
                for missing in ({name: None}, {name: '""'}):
                    self.write_old(service, **missing)
                    code = self.run_script("--services", service)
                    self.assertEqual(code, 0 if name in OPTIONAL else 1, (service, name))
                    if name not in OPTIONAL:
                        self.assertEqual(self.states(service)[name], "MISSING")
                        self.assertFalse(self.new.exists(), "something was written")
                    shutil.rmtree(str(self.new), ignore_errors=True)
            self.write_old(service)

    def test_one_missing_name_writes_no_file_at_all(self):
        self.write_old("student", DATABASE_URL=None)
        self.assertEqual(self.run_script(), 1)
        self.assertFalse(self.new.exists())

    def test_without(self):
        self.write_old("assessment", RDM_BASE_URL=None, RDM_CREDENTIAL_KEY=None)
        self.assertEqual(self.run_script("--without", "RDM_BASE_URL,RDM_CREDENTIAL_KEY"), 0, self.output)
        self.assertEqual(self.states("assessment")["RDM_BASE_URL"], "left out")
        self.assertNotIn("RDM_BASE_URL", self.values("assessment"))
        self.assertEqual(self.run_script("--without", "RDM_BASE"), 1)
        self.assertIn("RDM_BASE", self.output)

    def test_the_command_line(self):
        for service, code in (("employee", 0), ("nobody", 1)):
            command = [sys.executable, str(SCRIPT), "--old", str(self.old), "--new", str(self.new), "--services", service]
            result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            self.assertEqual(result.returncode, code)
            self.assertNotIn(b"Traceback", result.stderr)
        self.assertEqual([path.name for path in self.new.iterdir()], ["employee-service.env"])

    def test_check_writes_nothing(self):
        self.assertEqual(self.run_script("--check"), 0)
        self.assertEqual(self.states("identity")["JWT_SECRET"], "new")
        self.assertFalse(self.new.exists())

    def test_values_that_would_change_on_the_way_are_refused(self):
        for value in ("made-up$name", '"made-up\\n"', '"made-up', "'made-up"):
            self.write_old("identity", RESEND_API_KEY=value)
            self.assertEqual(self.run_script(), 1, value)
            self.assertIn("RESEND_API_KEY", self.output)
            self.assertFalse(self.new.exists())

    def test_an_unknown_service_or_a_missing_old_file_is_named(self):
        self.assertEqual(self.run_script("--services", "identity,nobody"), 1)
        self.assertIn("nobody", self.output)
        (self.old / "employee-service.env").unlink()
        self.assertEqual(self.run_script(), 1)
        self.assertEqual(self.states("employee")["DATABASE_URL"], "MISSING")

    @unittest.skipUnless(shutil.which("docker"), "needs docker")
    def test_compose_reads_the_same_values(self):
        self.run_script()
        compose = self.folder / "compose.yaml"
        path = self.new / "identity-service.env"
        compose.write_text(json.dumps({"services": {"one": {"image": "none", "env_file": [str(path)]}}}))
        result = subprocess.run(
            ["docker", "compose", "-f", str(compose), "config", "--format", "json"],
            stdout=subprocess.PIPE, check=True, env=dict(os.environ, name="changed"),
        )
        seen = json.loads(result.stdout.decode())["services"]["one"]["environment"]
        self.assertEqual(seen["S3_SECRET_ACCESS_KEY"].replace("$$", "$"), OLD["S3_SECRET_ACCESS_KEY"][1:-1])
        self.assertEqual(seen["RESEND_FROM_EMAIL"], OLD["RESEND_FROM_EMAIL"])
        self.assertEqual(seen["JWT_SECRET"], self.values("identity")["JWT_SECRET"])


class ExampleAddressesTest(unittest.TestCase):
    def test_every_service_address_has_the_port_of_that_service(self):
        texts = {
            path.parent.name.upper().replace("-", "_"): path.read_text()
            for path in (ROOT / "services").glob("*/.env.example")
        }
        ports = {
            name: re.search(r"^PORT=(\d+)$", text, re.M).group(1)
            for name, text in texts.items()
        }
        seen = 0
        for owner, text in texts.items():
            for name, port in re.findall(r"^([A-Z]+_SERVICE)_URL=http://[^:]+:(\d+)$", text, re.M):
                seen += 1
                self.assertEqual(ports[name], port, f"{name}_URL in {owner}")
        self.assertGreater(seen, 20)


if __name__ == "__main__":
    unittest.main()
