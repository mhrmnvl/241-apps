#!/usr/bin/env python3
import base64
import hashlib
import json
import os
import secrets
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

from dev_site_content import seed_public_content

ROOT = Path(__file__).resolve().parents[2]
LOCAL_GATEWAY = "http://127.0.0.1:8083"
LOCAL_IDENTITY = "241-apps-dev-identity-service-1"
PROJECT = "241-apps-dev"
GATEWAY = os.environ.get("DEV_GATEWAY", LOCAL_GATEWAY)
IDENTITY = os.environ.get("DEV_IDENTITY", LOCAL_IDENTITY)
DOCKER = ["docker", "--host", "unix:///var/run/docker.sock"]
HOSTS = {name: app["dev"] for name, app in json.loads((ROOT / "infra/hosts.json").read_text())["apps"].items()}
ROLES = json.loads((ROOT / "services/identity-service/catalog/default_roles.json").read_text())["roles"]
SUBJECTS = ["Matematika", "Bahasa Indonesia", "Fikih"]


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *_):
        return None


class Site:
    def __init__(self):
        self.token = None
        self.people = 0
        self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect)

    def send(self, app, method, path, body=None, **headers):
        headers.update({"Host": HOSTS[app], "Origin": "https://" + HOSTS[app], "Content-Type": "application/json"})
        if self.token:
            headers["Authorization"] = "Bearer " + self.token
        data = None if body is None else json.dumps(body).encode()
        try:
            return self.opener.open(urllib.request.Request(GATEWAY + path, data, headers, method=method), timeout=30)
        except urllib.error.HTTPError as answer:
            if answer.code == 302:
                return answer
            sys.exit("%s %s: %d %s" % (method, path, answer.code, answer.read().decode()))

    def call(self, app, method, path, body=None):
        answer = self.send(app, method, path, body).read()
        return json.loads(answer)["data"] if answer else None

    def sign_in(self, login, password):
        verifier = secrets.token_urlsafe(48)
        challenge = base64.urlsafe_b64encode(hashlib.sha256(verifier.encode()).digest()).decode().rstrip("=")
        callback = "https://%s/oauth/callback" % HOSTS["account"]
        cookie = self.send("account", "POST", "/sso/login", {"login": login, "password": password}).headers["Set-Cookie"]
        answer = self.send("account", "GET", "/sso/authorize?" + urllib.parse.urlencode({
            "app": "account", "redirect_uri": callback, "code_challenge": challenge, "code_challenge_method": "S256",
            "state": secrets.token_urlsafe(16)}), Cookie=cookie.split(";")[0])
        code = urllib.parse.parse_qs(urllib.parse.urlsplit(answer.headers["Location"]).query)["code"][0]
        self.token = self.add("account", "/sso/exchange", code=code, code_verifier=verifier, redirect_uri=callback)["accessToken"]

    def get(self, app, path):
        return self.call(app, "GET", path)

    def add(self, app, path, **body):
        return self.call(app, "POST", path, body)

    def person(self, name, gender="MALE", born="1985-01-15"):
        self.people += 1
        return {"name": name, "nik": "99%014d" % self.people, "gender": gender, "birthPlace": "Bandung", "birthDate": born}



def require_local_stack():
    if GATEWAY != LOCAL_GATEWAY or IDENTITY != LOCAL_IDENTITY or os.environ.get("DOCKER_CONTEXT"):
        sys.exit("this script requires the local 241-apps-dev gateway and Docker daemon")
    containers = json.loads(subprocess.check_output(
        [*DOCKER, "inspect", IDENTITY, PROJECT + "-gateway-1"], text=True))
    identity, gateway = containers
    for container, service in ((identity, "identity-service"), (gateway, "gateway")):
        labels = container["Config"]["Labels"]
        if labels.get("com.docker.compose.project") != PROJECT or labels.get("com.docker.compose.service") != service:
            sys.exit("this script requires the local 241-apps-dev containers")
    bindings = gateway["NetworkSettings"]["Ports"].get("8080/tcp") or []
    if {"HostIp": "127.0.0.1", "HostPort": "8083"} not in bindings:
        sys.exit("the local development gateway is not bound to 127.0.0.1:8083")


def main():
    require_local_stack()
    site = Site()
    admin_password, password = secrets.token_urlsafe(15), secrets.token_urlsafe(12)
    subprocess.run(
        [*DOCKER, "exec", "-e", "SEED_ADMIN_PASSWORD", "-e", "SEED_ADMIN_RESET=true", IDENTITY, "/usr/local/bin/service", "--seed-admin"],
        env=dict(os.environ, SEED_ADMIN_PASSWORD=admin_password), check=True, stdout=subprocess.DEVNULL)
    print("admin password: " + admin_password)
    site.sign_in("admin", admin_password)
    if site.get("academic", "/academic-years"):
        sys.exit("the dev site has data already")

    today = datetime.now(ZoneInfo("Asia/Jakarta")).date()
    start = today.year - (today.month < 7)
    year = site.add("academic", "/academic-years", name="%d/%d" % (start, start + 1), startYear=start)
    terms = [
        site.add("academic", "/semester-types", code=code, name=name, sequence=number + 1)
        for number, (code, name) in enumerate([("ODD", "Ganjil"), ("EVEN", "Genap")])
    ]
    periods = [("%d-07-01" % start, "%d-12-31" % start), ("%d-01-01" % (start + 1), "%d-06-30" % (start + 1))]
    semesters = [
        site.add("academic", "/semesters", academicYearId=year["id"], typeId=term["id"], startDate=first, endDate=last)
        for term, (first, last) in zip(terms, periods)
    ]
    semester = semesters[today.month < 7]
    site.call("academic", "PATCH", "/academic-years/%s/activate" % year["id"], {"semesterId": semester["id"], "previousYearId": None})
    curriculum = site.add("academic", "/curricula", academicYearId=year["id"], name="Kurikulum Contoh", isActive=True)
    subjects = [site.add("academic", "/subjects", name=name) for name in SUBJECTS]
    for subject in subjects:
        site.add("academic", "/curriculum-subjects", curriculumId=curriculum["id"], subjectId=subject["id"], passingScore=70)

    kind = site.get("employee", "/employment-types")[0]["id"]
    roles = {role["code"]: role["id"] for role in site.get("admin", "/roles?limit=100")}
    staff = {}
    for role in ROLES:
        if role["code"] in ("SUPER_ADMIN", "STUDENT", "APPLICANT"):
            continue
        login = role["code"].lower().replace("_", ".")
        employee = site.add("employee", "/employees", employmentTypeId=kind, username=login, password=password,
                            **site.person("Contoh " + role["name"]))
        if role["code"] != "EMPLOYEE":
            site.add("admin", "/roles/%s/assign" % roles[role["code"]], userId=employee["userId"])
        staff[role["code"]] = employee

    parent = site.get("academic", "/occupations")[0]["id"]
    student_ids = []
    for level, name in ((7, "VII"), (8, "VIII"), (9, "IX")):
        grade = site.add("academic", "/grades", level=level, name=name)
        site.add("academic", "/grade-academic-years", gradeId=grade["id"], academicYearId=year["id"], curriculumId=curriculum["id"])
        classroom = site.add("academic", "/classrooms", academicYearId=year["id"], gradeId=grade["id"], code=name + "-A", capacity=32)
        for subject in subjects:
            site.add("academic", "/teaching-assignments", employeeId=staff["TEACHER"]["id"], classroomIds=[classroom["id"]],
                     subjectId=subject["id"], semesterId=semester["id"])
        if level == 7:
            site.add("academic", "/classroom-supervisors", classroomId=classroom["id"], employeeId=staff["TEACHER"]["id"],
                     semesterId=semester["id"])
        for number in range(1, 6):
            code = "%d%02d" % (level, number)
            father = site.person("Ayah Contoh " + code)
            del father["gender"]
            student = site.add("academic", "/students/with-relations", username="siswa." + code, password=password, nis="99" + code,
                     classroomId=classroom["id"], gradeId=grade["id"],
                     parents=[dict(father, occupationId=parent, relation="FATHER", isPrimary=True, phone="0800000%s" % code)],
                     **site.person("Siswa Contoh " + code, ("MALE", "FEMALE")[number % 2], "%d-03-10" % (start - level - 5)))
            student_ids.append(student["id"])

    seed_public_content(site, year, semester, staff, student_ids, today)

    print("password of every other account: " + password)
    print("accounts: %s, siswa.701 to siswa.905" % ", ".join(code.lower().replace("_", ".") for code in staff))


if __name__ == "__main__":
    main()
