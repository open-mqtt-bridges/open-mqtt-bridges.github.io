#!/usr/bin/env python3
"""Verify an image against two Hue instances in an internal Docker network."""

import argparse
import json
import shutil
import subprocess
import time
import uuid
from pathlib import Path
from tempfile import TemporaryDirectory

FIXTURES = Path(__file__).parent.resolve()
BROKER = "eclipse-mosquitto:2.0.22"


def docker(*args, check=True):
    return subprocess.run(
        ["docker", *args], check=check, capture_output=True, text=True, timeout=15
    )


def wait_for(predicate):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        if predicate():
            return
        time.sleep(0.1)
    raise AssertionError("timed out waiting for fixture")


def verify(image):
    with TemporaryDirectory(prefix="hue-contract-", dir="/tmp/opencode") as workdir:
        config = Path(workdir) / "mosquitto.conf"
        config.write_text("listener 1883\nallow_anonymous true\nlog_type all\n")
        config.chmod(0o644)
        api_fixture = Path(workdir) / "hue-api.cjs"
        bridge_fixture = Path(workdir) / "hue-contract.yml"
        shutil.copyfile(FIXTURES / api_fixture.name, api_fixture)
        shutil.copyfile(FIXTURES / bridge_fixture.name, bridge_fixture)
        api_fixture.chmod(0o644)
        bridge_fixture.chmod(0o644)
        network = f"hue-contract-{uuid.uuid4().hex[:8]}"
        broker, api, monitor, bridge = (f"{network}-{name}" for name in ("broker", "api", "monitor", "bridge"))
        docker("network", "create", "--internal", network)

        def request(url, method="GET"):
            script = (
                "fetch(process.argv[1], {method:process.argv[2], headers:{origin:'https://fixture.invalid',"
                "'access-control-request-method':'GET','access-control-request-headers':'x-fixture'}})"
                ".then(async r=>console.log(JSON.stringify({status:r.status,headers:Object.fromEntries(r.headers),"
                "body:(r.headers.get('content-type')||'').includes('json')?await r.json():await r.text()})))"
                ".catch(()=>process.exit(1))"
            )
            result = docker("exec", api, "node", "-e", script, url, method, check=False)
            return json.loads(result.stdout) if result.returncode == 0 else None

        def observed():
            return [json.loads(line) for line in docker("logs", monitor).stdout.splitlines()]

        def published(topic, value):
            return any(row["topic"] == topic and (row["payload"] or "") == value for row in observed())

        def send(topic, payload):
            docker("exec", broker, "mosquitto_pub", "-h", "localhost", "-t", topic, "-m", payload)

        try:
            docker("run", "-d", "--name", broker, "--network", network, "--network-alias", "broker",
                   "-v", f"{config}:/fixtures/mosquitto.conf:ro", BROKER, "mosquitto", "-c", "/fixtures/mosquitto.conf")
            docker("run", "-d", "--name", api, "--network", network, "--network-alias", "api",
                   "--entrypoint", "node", "-v", f"{api_fixture}:/fixture.cjs:ro", "hue-node:baseline", "/fixture.cjs")
            wait_for(lambda: request("http://127.0.0.1:8080/requests") is not None)
            docker("run", "-d", "--name", monitor, "--network", network, BROKER,
                   "mosquitto_sub", "-h", "broker", "-i", "monitor", "-t", "fixture/#", "-F", "%j")
            wait_for(lambda: "Received SUBSCRIBE from monitor" in docker("logs", broker).stderr)
            docker("run", "-d", "--name", bridge, "--network", network, "--network-alias", "hue",
                   "-e", "CORS_ORIGIN=https://fixture.invalid",
                   "-v", f"{bridge_fixture}:/app/config/config.yml:ro", image)
            wait_for(lambda: published("fixture/first/bridge/connected", "true")
                     and published("fixture/second/bridge/connected", "true"))
            health = request("http://hue:3000/health")
            assert health["status"] == 200 and health["body"]["name"] == "hue-mqtt-bridge"
            assert health["body"]["version"] == "1.0.3" and health["body"]["uptime"] >= 0
            assert request("http://hue:3000/readyz")["body"] == {"status": "ok"}
            preflight = request("http://hue:3000/health", "OPTIONS")
            assert preflight["status"] == 204, preflight
            assert preflight["headers"]["access-control-allow-origin"] == "https://fixture.invalid"
            assert preflight["headers"]["access-control-allow-headers"] == "*"
            assert published("fixture/first/lights/1/info/name", "Desk")
            assert published("fixture/second/lights/2/state/on", "false")
            assert any(row["topic"] == "fixture/first/lights/1/state/json"
                       and json.loads(row["payload"]) == {"on": False, "xy": [0.1, 0.2]} for row in observed())
            assert not any("/state/xy" in row["topic"] or "/disabled/" in row["topic"] for row in observed())

            def upstream():
                return request("http://api:8080/requests")["body"]

            send("fixture/second/lights/1/command/json", '{"state":{"on":true}}')
            send("fixture/first/lights/999/command/json", '{"state":{"on":true}}')
            send("fixture/first/lights/1/command/json", '{"state":{}}')
            send("fixture/first/lights/1/command/json", '{"state":{"on":true,"xy":[0.3,0.4]}}')
            wait_for(lambda: published("fixture/first/lights/1/command/json", ""))
            wait_for(lambda: any(row["method"] == "PUT" for row in upstream()))
            assert [row for row in upstream() if row["method"] == "PUT"] == [
                {"method": "PUT", "path": "/api/first/lights/1/state", "body": {"on": True, "xy": [0.3, 0.4]}}
            ]
            assert not any("/disabled/" in row["path"] for row in upstream())
            send("fixture/second/bridge/command/refresh", "refresh")
            wait_for(lambda: published("fixture/second/bridge/command/refresh", ""))
            wait_for(lambda: sum(row["path"] == "/api/second/lights" for row in upstream()) >= 2)
            assert all(row["qos"] == 0 and not row["retain"] for row in observed())

            docker("stop", "--time", "1", broker)
            wait_for(lambda: request("http://hue:3000/readyz")["status"] == 503)
            assert request("http://hue:3000/health")["status"] == 200
            docker("start", broker)
            wait_for(lambda: request("http://hue:3000/readyz")["status"] == 200)
            send("fixture/second/lights/2/command/json", '{"state":{"on":true}}')
            wait_for(lambda: any(row["path"] == "/api/second/lights/2/state" for row in upstream()))
            print("Hue instance isolation, CORS, commands, broker outage and recovery passed")
        except (AssertionError, subprocess.SubprocessError):
            result = docker("logs", bridge, check=False)
            print((result.stdout + result.stderr)[-2500:])
            result = docker("logs", api, check=False)
            print((result.stdout + result.stderr)[-2500:])
            result = docker("logs", monitor, check=False)
            print((result.stdout + result.stderr)[-2500:])
            raise
        finally:
            docker("rm", "-f", bridge, monitor, api, broker, check=False)
            docker("network", "rm", network)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image")
    verify(parser.parse_args().image)
