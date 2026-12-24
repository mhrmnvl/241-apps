import json
import re
import sys

KEPT = ("image", "command", "entrypoint", "environment", "healthcheck", "mem_limit", "deploy", "read_only", "tmpfs",
        "user", "cap_drop", "security_opt")
LIMITS = {"THROTTLE_LIMIT": "10000", "AUTH_THROTTLE_LIMIT": "10000", "PORTAL_THROTTLE_LIMIT": "10000",
          "REGISTER_RATE_LIMIT_PER_MIN": "10000"}
WINDOWS = ("THROTTLE_TTL", "AUTH_THROTTLE_TTL", "PORTAL_THROTTLE_TTL")
REMOVED = ("RESEND_API_KEY", "RDM_BASE_URL")


def isolate(config, side, suffix, chosen):
    services = {}
    for name, service in config["services"].items():
        if chosen and name not in chosen:
            continue
        kept = {key: service[key] for key in KEPT if service.get(key) is not None}
        if "healthcheck" in kept:
            kept["healthcheck"]["retries"] = 60
        environment = {key: value for key, value in (service.get("environment") or {}).items() if key not in REMOVED}
        if name.endswith("-service"):
            environment.update(LIMITS, **dict.fromkeys(WINDOWS, "1000" if side == "old" else "1s"))
        for key in ("DATABASE_URL", "DIRECT_URL"):
            if environment.get(key):
                environment[key] = re.sub(r"(/[a-z]+)(\?.*)?$", lambda m: m.group(1) + suffix + (m.group(2) or ""),
                                          environment[key])
        kept.update(environment=environment, container_name="{}-{}".format(side, re.sub("-service$", "", name)),
                    networks={"side": {"aliases": [name]}}, restart="no")
        services[name] = kept
    return {"name": "rehearsal-" + side, "services": services,
            "networks": {"side": {"name": "rehearsal-" + side, "external": True}}}


if __name__ == "__main__":
    json.dump(isolate(json.load(sys.stdin), sys.argv[1], sys.argv[2], sys.argv[3:]), sys.stdout, indent=1)
