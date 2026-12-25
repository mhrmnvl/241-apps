import base64
import hashlib
import json
import os
import re
import stat
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
import urllib.parse
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from socketserver import ThreadingMixIn

import support
from compare_answers import Accepted, Values, judge, shared_endpoints
from compare_schemas import DATABASES, apply

USER = "00000000-0000-4000-8000-000000000001"
CALLBACK = "https://accounts.mts241alikhlash.sch.id/oauth/callback"
SIGNED = "https://storage.example/a.png?X-Amz-Date={0}&X-Amz-Signature={0}"


def answer(body, status=200, kind="application/json"):
    return status, kind, body if isinstance(body, bytes) else json.dumps(body).encode()


class Judge(unittest.TestCase):
    def setUp(self):
        self.accepted = Accepted({"renamed": {"identifier": "username"}, "differences": [
            {"endpoint": "hr /a", "path": "data[].at", "class": "value", "reason": "time of the answer"}]})

    def verdict(self, old, new):
        return judge("hr /a", old if isinstance(old, tuple) else answer({"data": old}),
                     new if isinstance(new, tuple) else answer({"data": new}), self.accepted)[0]

    def test_equal_in_another_form(self):
        for old, new in [
                (1200, "1200.00"), ("1200", 1200), ("1200.00", "1200"), (0.5, "0.50"),
                ("2026-07-01T17:30:00.000Z", "2026-07-01T17:30:00Z"),
                ("2026-07-01T17:30:00.120Z", "2026-07-02T00:30:00.12+07:00"),
                ({"identifier": "a"}, {"username": "a"}), (SIGNED.format(1), SIGNED.format(2)),
                ({"a": 1, "b": [None, True]}, {"b": [None, True], "a": 1})]:
            self.assertEqual(self.verdict(old, new), "same", (old, new))

    def test_different(self):
        for old, new, expected in [
                ({"a": 1}, {}, "shape"), ({}, {"a": None}, "shape"), ({"a": 1}, {"a": [1]}, "shape"),
                (1200, 1201, "value"), (1200, "1200.01", "value"), ("0012", "12", "value"), ("007", 7, "value"),
                (True, 1, "value"), (None, 0, "value"), (None, "", "value"), ("a", "b", "value"),
                ("2026-07-01T17:30:00Z", "2026-07-01T10:30:00Z", "value"),
                ("https://a.example/1", "https://a.example/2", "value"),
                ([1, 2, 2], [2, 1, 2], "order"), ([1, 2, 2], [2, 1, 1], "value"),
                ([], [1], "value"), ([1], [], "value"),
                ([{"id": 1, "n": "2.0"}, {"id": 2, "n": 3}], [{"id": 2, "n": 3}, {"id": 1, "n": 2}], "order")]:
            self.assertEqual(self.verdict(old, new), expected, (old, new))

    def test_status_and_files(self):
        self.assertEqual(self.verdict(answer({}, 200), answer({}, 403)), "status")
        for broken in (0, 401, 429, 500, 502):
            self.assertEqual(self.verdict(answer({}, broken), answer({}, broken)), "failed", broken)
        self.assertEqual(self.verdict(answer({}, 500), answer({}, 503)), "status")
        pdf = "application/pdf"
        self.assertEqual(self.verdict(answer(b"%PDF 1", kind=pdf), answer(b"%PDF 2", kind=pdf)), "same")
        self.assertEqual(self.verdict(answer(b"%PDF 1", kind=pdf), answer({})), "shape")

    def test_an_equal_refusal_compares_nothing(self):
        for status in (400, 403, 404, 409, 422):
            self.assertEqual(self.verdict(answer({"message": "a"}, status), answer({"message": "b", "code": "C"}, status)),
                             "refused", status)
        self.assertEqual(self.verdict(answer({}, 403), answer({}, 404)), "status")

    def test_an_empty_answer_against_one_with_content(self):
        rows, head = answer(b"name\r\na\r\n", kind="text/csv"), answer(b"name\r\n", kind="text/csv")
        file, nothing = answer(b"%PDF 1", kind="application/pdf"), answer(b"", kind="application/pdf")
        for full, empty in ((answer({"data": [1]}), answer(b"")), (rows, head), (file, nothing)):
            self.assertEqual(self.verdict(full, empty), "shape", full)
            self.assertEqual(self.verdict(empty, full), "shape", full)
            self.assertEqual(self.verdict(empty, empty), "same", empty)

    def test_accepted_only_covers_its_own_path(self):
        self.assertEqual(self.verdict([{"at": 1, "n": 1}], [{"at": 2, "n": 1}]), "accepted")
        self.assertEqual(self.verdict([{"at": 1, "n": 1}], [{"at": 2, "n": 2}]), "value")

    def test_an_accepted_value_does_not_cover_a_missing_field(self):
        self.assertEqual(self.verdict([{"at": 1, "n": 1}], [{"n": 1}]), "shape")

    def test_an_accepted_difference_needs_a_reason(self):
        with self.assertRaises(SystemExit):
            Accepted({"renamed": {}, "differences": [{"endpoint": "hr /a", "path": "x", "class": "value", "reason": ""}]})
        with self.assertRaises(SystemExit):
            Accepted({"renamed": {}, "differences": [{"endpoint": "hr /a", "path": "x", "reason": "known"}]})


class Server(ThreadingMixIn, HTTPServer):
    daemon_threads = True

    def __init__(self, field, routes):
        super().__init__(("127.0.0.1", 0), Handler)
        self.field, self.routes, self.logins, self.valid, self.expire = field, routes, 0, set(), set()
        self.challenge = None
        threading.Thread(target=self.serve_forever, daemon=True).start()


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, status, kind, body, headers=()):
        self.send_response(status)
        for name in headers:
            self.send_header(name, headers[name])
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])).decode())
        if self.headers["Origin"] != "https://" + self.headers["Host"]:
            return self.reply(*answer({}, 403))
        if self.path == "/sso/login" and set(body) == {self.server.field, "password"}:
            if body["password"] != "secret":
                return self.reply(*answer({}, 401))
            return self.reply(204, "", b"", {"Set-Cookie": "__Host-sso_session=central; Path=/; Secure; HttpOnly"})
        challenge = base64.urlsafe_b64encode(hashlib.sha256(body.get("code_verifier", "").encode()).digest()).decode()
        if self.path != "/sso/exchange" or body != {"code": "once", "code_verifier": body.get("code_verifier"),
                                                    "redirect_uri": CALLBACK} \
                or self.server.challenge != challenge.rstrip("="):
            return self.reply(*answer({}, 400))
        self.server.logins += 1
        token = "token-{}".format(self.server.logins)
        self.server.valid.add(token)
        return self.reply(*answer({"data": {"accessToken": token}}))

    def authorize(self):
        query = dict(urllib.parse.parse_qsl(urllib.parse.urlsplit(self.path).query))
        self.server.challenge = query.pop("code_challenge", None)
        good = self.headers["Cookie"] == "__Host-sso_session=central" and query == {
            "app": "account", "redirect_uri": CALLBACK, "code_challenge_method": "S256", "state": "rehearsal-of-the-move"}
        return self.reply(302, "", b"", {"Location": CALLBACK + "?code=once&state=rehearsal" if good else "/login"})

    def do_GET(self):
        if self.path.startswith("/sso/authorize?"):
            return self.authorize()
        if self.path == "/internal":
            known = self.headers.get("x-provisioning-token") == "between-" + self.server.field
            return self.reply(*(answer({"data": 1}) if known else answer({}, 401)))
        token = self.headers.get("Authorization", "")[7:]
        if token not in self.server.valid or self.path in self.server.expire:
            self.server.expire.discard(self.path)
            self.server.valid.discard(token)
            return self.reply(*answer({}, 401))
        return self.reply(*self.server.routes.get(self.path, answer({}, 404)))


def contract(*paths):
    found = {}
    for path in paths:
        path, _, query = path.partition("?")
        names = [name for name in query.split(",") if name]
        found[path] = {"get": {"parameters": [{"in": "query", "name": name, "required": True} for name in names]}}
    return json.dumps({"paths": found})


class Run(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.file("accounts.json", {"SUPER_ADMIN": {"login": "root", "password": "secret", "userId": USER}})
        self.file("samples.json", {"parameters": {"day": {"database": "hr", "sql": "SELECT day"}}, "endpoints": {}})
        self.file("accepted.json", {"renamed": {}, "differences": []})
        fake = self.folder / "pg"
        fake.write_text("#!/bin/sh\necho \"$@\" >>{0}/pg-calls\nprintf 'day\\nMONDAY\\n'\n".format(self.folder))
        fake.chmod(fake.stat().st_mode | stat.S_IXUSR)

    def file(self, name, data):
        (self.folder / name).write_text(json.dumps(data))

    def compare(self, paths, old, new, *more):
        for side in ("old", "new"):
            for service in DATABASES:
                (self.folder / side / service).mkdir(parents=True, exist_ok=True)
                (self.folder / side / service / "openapi.json").write_text(
                    contract(*(paths if service == "hr" else [])))
        self.old, self.new = Server("identifier", old), Server("login", new)
        self.addCleanup(self.old.server_close)
        self.addCleanup(self.new.server_close)
        self.addCleanup(self.old.shutdown)
        self.addCleanup(self.new.shutdown)
        return self.again(*more)

    def again(self, *more):
        out = self.folder / "out.json"
        if out.exists():
            out.unlink()
        done = subprocess.run(
            [sys.executable, str(support.MOVE / "compare_answers.py"), "--old-contracts", str(self.folder / "old"),
             "--new-contracts", str(self.folder / "new"), "--old", "http://127.0.0.1:{}".format(self.old.server_port),
             "--new", "http://127.0.0.1:{}".format(self.new.server_port), "--accounts", str(self.folder / "accounts.json"),
             "--pg", str(self.folder / "pg"), "--samples", str(self.folder / "samples.json"),
             "--accepted", str(self.folder / "accepted.json"), "--out", str(out), *more],
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            env=dict(os.environ, OLD_SERVICE_TOKEN="between-identifier", NEW_SERVICE_TOKEN="between-login"))
        text = out.read_text() if out.exists() else "{}"
        self.assertNotIn("secret", done.stdout.decode() + text)
        return done.returncode, done.stdout.decode(), json.loads(text)

    def test_ids_come_from_the_list_and_samples_from_sql(self):
        rows = answer({"data": [{"id": "a"}, {"id": "b"}, {"id": "c"}, {"id": "d"}]})
        routes = {"/things": rows, "/plan?day=MONDAY": answer({"data": 1})}
        routes.update({"/things/" + n: answer({"data": n}) for n in "abcd"})
        code, output, found = self.compare(["/things", "/things/{id}", "/plan?day", "/health"], routes, routes)
        self.assertEqual(code, 0, output)
        self.assertEqual(found["results"], [
            {"service": "hr", "endpoint": "/plan", "role": "SUPER_ADMIN", "class": "same", "count": 1},
            {"service": "hr", "endpoint": "/things", "role": "SUPER_ADMIN", "class": "same", "count": 1},
            {"service": "hr", "endpoint": "/things/{id}", "role": "SUPER_ADMIN", "class": "same", "count": 3}])
        self.assertEqual(found["notAsked"], [])
        self.assertIn("-d hr", (self.folder / "pg-calls").read_text())

    def test_an_endpoint_without_a_value_is_not_asked(self):
        routes = {"/things": answer({"data": []}), "/x/1": answer({})}
        code, output, found = self.compare(["/things", "/things/{id}", "/x/{number}"], routes, routes)
        self.assertEqual(code, 0, output)
        self.assertEqual({(row["endpoint"], row["reason"]) for row in found["notAsked"]},
                         {("/things/{id}", "no value for id"), ("/x/{number}", "no source for number")})
        self.assertIn("1 of 3 endpoints asked", output)
        self.assertNotIn("{id}", json.dumps(found["results"]))

    def test_a_difference_is_counted_and_only_shown_on_request(self):
        old, new = {"/things": answer({"data": {"name": "Santri Rahasia"}})}, {"/things": answer({"data": {"name": "Lain"}})}
        code, output, found = self.compare(["/things"], old, new)
        self.assertEqual(code, 1)
        self.assertEqual(found["results"][0]["class"], "value")
        self.assertNotIn("Rahasia", output + json.dumps(found))
        code, output, found = self.again("--show", "hr /things")
        self.assertIn("Santri Rahasia", output)
        self.assertEqual(found, {})

    def test_accepted_entries_are_counted_and_unused_ones_reported(self):
        self.file("accepted.json", {"renamed": {}, "differences": [
            {"endpoint": "hr /things", "path": "data", "class": "value", "reason": "known"},
            {"endpoint": "hr /things", "path": "data.gone", "class": "value", "reason": "old"}]})
        code, output, found = self.compare(["/things"], {"/things": answer({"data": 1})}, {"/things": answer({"data": 2})})
        self.assertEqual(code, 0, output)
        self.assertEqual(found["results"][0]["class"], "accepted")
        self.assertEqual([entry["path"] for entry in found["unusedAccepted"]], ["data.gone"])
        self.assertIn("matches nothing: hr /things data.gone", output)

    def test_an_answer_that_fails_on_both_sides_is_named_but_no_difference(self):
        code, output, found = self.compare(["/things"], {"/things": answer({}, 500)}, {"/things": answer({}, 500)})
        self.assertEqual((code, found["results"][0]["class"]), (0, "failed"), output)
        self.assertIn("failed on both sides, nothing was compared: hr /things", output)

    def test_an_endpoint_that_showed_nothing_is_named(self):
        ids = answer({"data": [{"id": "a"}, {"id": "b"}]})
        routes = {"/things": ids, "/things/b": answer({"data": 1}), "/none": answer({"data": {"items": [], "total": 0}})}
        code, output, found = self.compare(["/things", "/things/{id}", "/closed", "/none"], routes, routes)
        self.assertEqual(code, 0, output)
        self.assertEqual(found["nothingShown"], ["hr /closed"])
        self.assertEqual(found["emptyOnBothSides"], ["hr /none"])
        self.assertIn("nobody got an answer with content: hr /closed", output)
        self.assertIn("empty on both sides: hr /none", output)
        self.assertIn("refused 2", output)

    def test_an_endpoint_between_services_gets_the_service_token(self):
        code, output, found = self.compare(["/internal"], {}, {})
        self.assertEqual((code, found["results"][0]["class"]), (0, "same"), output)
        self.assertEqual((self.old.logins, self.new.logins), (1, 1))

    def test_an_expired_token_logs_in_once_more(self):
        routes = {"/things": answer({"data": 1})}
        self.compare(["/things"], routes, routes)
        self.new.logins, self.new.expire = 0, {"/things"}
        code, output, found = self.again()
        self.assertEqual(code, 0, output)
        self.assertEqual(self.new.logins, 2)
        self.assertEqual(found["results"][0]["class"], "same")


    def test_a_refused_login_stops_with_its_status(self):
        self.file("accounts.json", {"SUPER_ADMIN": {"login": "root", "password": "wrong", "userId": USER}})
        code, output, found = self.compare(["/things"], {}, {})
        self.assertEqual((code, found), (1, {}))
        self.assertIn("old: login as SUPER_ADMIN failed with 401", output)


class Rapors(unittest.TestCase):
    def open(self, routes, cards="e1 e2 e3 gone"):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        folder = Path(folder.name)
        (folder / "accounts.json").write_text(json.dumps({"SUPER_ADMIN": {"login": "root", "password": "secret", "userId": USER}}))
        (folder / "pg").write_text("""#!/bin/sh
case "$*" in
  *" assessment") printf '%s\\n' {} ;;
  *" student") printf 'e1,7a,s1\\ne2,7a,s1\\ne3,9c,s2\\n' ;;
esac
""".format(cards))
        (folder / "pg").chmod(0o755)
        server = Server("login", routes)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        done = subprocess.run(
            [sys.executable, str(support.MOVE / "open_rapors.py"), "--accounts", str(folder / "accounts.json"),
             "--pg", str(folder / "pg"), "--new", "http://127.0.0.1:{}".format(server.server_port)],
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return done.returncode, done.stdout.decode()

    @staticmethod
    def card(name, draft=False):
        return {"enrollmentId": name, "isDraft": draft, "studentName": "Santri Rahasia"}

    def test_every_class_with_a_published_rapor_is_opened(self):
        first = "/report-card-formats/classrooms/7a/data?semesterId=s1"
        second = "/report-card-formats/classrooms/9c/data?semesterId=s2"
        routes = {first: answer({"data": {"students": [self.card("e1"), self.card("e2"), self.card("new", True)]}}),
                  second: answer({"data": {"students": [self.card("e3")]}})}
        code, output = self.open(routes)
        self.assertEqual(code, 0, output)
        self.assertIn("3 of 3 published rapors opened, 2 classes asked, 0 answers are not 200", output)
        self.assertIn("1 published rapors have no active enrollment", output)
        code, output = self.open(dict(routes, **{second: answer({"message": "Santri Rahasia"}, 500)}))
        self.assertEqual(code, 1, output)
        self.assertIn("2 of 3 published rapors opened, 2 classes asked, 1 answers are not 200", output)
        self.assertIn("class 9c, semester s2: status 500", output)
        self.assertNotIn("Rahasia", output)
        code, output = self.open(dict(routes, **{first: answer({"data": {"students": [self.card("e1"), self.card("e2", True)]}})}))
        self.assertEqual(code, 1, output)
        self.assertIn("class 7a, semester s1: 1 published rapors are not in the answer", output)

    def test_no_published_rapor_is_no_success(self):
        code, output = self.open({}, cards="")
        self.assertEqual(code, 1, output)
        self.assertIn("no published rapor was found", output)


class Samples(unittest.TestCase):
    def setUp(self):
        self.samples = json.loads((support.MOVE / "samples.json").read_text())
        archive = subprocess.Popen(["git", "-C", str(support.OLD_REPO), "archive", support.OLD_REF, "contracts"],
                                   stdout=subprocess.PIPE)
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        subprocess.run(["tar", "-x", "-C", folder.name], stdin=archive.stdout, check=True)
        archive.stdout.close()
        archive.wait()
        new = shutil.copytree(support.REPO / "contracts", Path(folder.name) / "new")
        (new / "employee").rename(new / "hr")
        self.endpoints = shared_endpoints(os.path.join(folder.name, "contracts"), str(new))

    def test_every_shared_endpoint_has_a_source_for_every_parameter(self):
        self.assertEqual(len(self.endpoints), 525 - 21)
        values = Values(self.samples, "none", "{database}", self.endpoints, None)
        self.assertEqual([(s, p, values.sources(s, p)[1]) for s, p, _, _ in self.endpoints if values.sources(s, p)[1]], [])
        known = {"{} {}".format(s, p) for s, p, _, _ in self.endpoints}
        self.assertEqual([name for name in self.samples["endpoints"] if name not in known], [])

    def test_every_sample_runs_on_the_old_schema_and_only_reads(self):
        entries = [(key.split(","), entry) for key, entry in self.samples["parameters"].items()]
        entries += [(entry["names"], entry) for entry in self.samples["endpoints"].values()]

        def check(db):
            mine = [(names, entry["sql"]) for names, entry in entries if entry["database"] == db]
            if not mine:
                return []
            name = support.name("samples_" + db)
            self.addCleanup(support.drop, name)
            apply(support.PG, name, support.old_migrations(db))
            text = "\\pset tuples_only off\n\\pset footer off\n" + "".join(
                sql.replace(":user", "'{}'".format(USER)) + "\n;\\echo =\n" for _, sql in mine)
            heads = [part.strip().split("\n")[0] for part in support.PG.psql(name, text, readonly=True).split("=\n")]
            return [(names, head) for (names, _), head in zip(mine, heads) if sorted(head.split("|")) != sorted(names)]

        with ThreadPoolExecutor(max_workers=3) as pool:
            self.assertEqual([wrong for found in pool.map(check, DATABASES) for wrong in found], [])
        self.assertFalse([sql for _, sql in entries if not re.match("SELECT ", sql["sql"])])


if __name__ == "__main__":
    unittest.main()
