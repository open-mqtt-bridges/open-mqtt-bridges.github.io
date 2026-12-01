#!/usr/bin/env python3
"""Verify an AdGuard image against disposable HTTP and MQTT fixtures."""

import argparse
import json
import subprocess
import time
import uuid
from pathlib import Path
from tempfile import TemporaryDirectory

FIXTURES = Path(__file__).parent.resolve()
SCENARIO = json.loads((FIXTURES / "adguard-contract.json").read_text())
MOSQUITTO = "eclipse-mosquitto:2.0.22"


def docker(*args, check=True):
    return subprocess.run(
        ["docker", *args], check=check, text=True, capture_output=True, timeout=15
    )


def lines(container):
    return [json.loads(line) for line in docker("logs", container).stdout.splitlines()]


def wait_for(condition):
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        if condition():
            return
        time.sleep(0.1)
    raise AssertionError("Timed out waiting for fixture")


def flatten(data, root):
    for key, value in data.items():
        topic = f"{root}/{key}"
        if isinstance(value, dict):
            yield from flatten(value, topic)
        else:
            yield topic, value if isinstance(value, str) else json.dumps(value, separators=(",", ":"))


def verify(image, readycheck, fixture_image, expect_legacy_parse_failure):
    with TemporaryDirectory(prefix="adguard-contract-", dir="/tmp/opencode") as directory:
        config = Path(directory) / "mosquitto.conf"
        config.write_text("listener 1883\nallow_anonymous true\nlog_type all\n")
        config.chmod(0o644)
        network = f"adguard-contract-{uuid.uuid4().hex[:8]}"
        broker, api, observer, bridge = (f"{network}-{name}" for name in ("broker", "api", "observer", "bridge"))
        docker("network", "create", "--internal", network)
        try:
            docker("run", "-d", "--name", broker, "--network", network, "--network-alias", "broker",
                   "-v", f"{config}:/fixtures/mosquitto.conf:ro", MOSQUITTO, "mosquitto", "-c", "/fixtures/mosquitto.conf")
            docker("run", "-d", "--name", api, "--network", network, "--network-alias", "api",
                   "--entrypoint", "node", "-v", f"{FIXTURES}:/fixtures:ro", fixture_image, "/fixtures/adguard-api.cjs")
            observer_cmd = ("--network", network, MOSQUITTO, "mosquitto_sub", "-h", "broker",
                            "-i", "observer", "-t", "adguard/#", "-F", "%j")
            docker("run", "-d", "--name", observer, *observer_cmd)
            wait_for(lambda: "Received SUBSCRIBE from observer" in docker("logs", broker).stderr)
            for whole, keys in [(True, True), (True, False), (False, True), (False, False)]:
                options = {
                    "MQTT_HOST": "broker", "MQTT_USERNAME": "fixture", "MQTT_PASSWORD": "fixture",
                    "ADGUARD_HOST": "http://api:8080", "ADGUARD_USERNAME": "fixture",
                    "ADGUARD_PASSWORD": "fixture", "ADGUARD_POLL_INTERVAL": "0",
                    "PUSH_JSON_OBJECT": str(whole).lower(), "PUSH_JSON_KEYS": str(keys).lower(),
                }
                env = [arg for key, value in options.items() for arg in ("-e", f"{key}={value}")]
                docker("run", "-d", "--name", bridge, "--network", network, *env, image)
                wait_for(lambda: docker("exec", bridge, *readycheck, check=False).returncode == 0)
                previous = len(lines(api))
                time.sleep(1.1)
                assert len(lines(api)) == previous, "polling disabled must leave the upstream idle"
                for step in SCENARIO["commands"]:
                    payload = json.dumps(step["payload"], separators=(",", ":"))
                    start = len(lines(observer))
                    docker("exec", broker, "mosquitto_pub", "-h", "localhost", "-t", "adguard/cmd", "-m", payload)
                    wait_for(
                        lambda: any(
                            event["topic"] == "adguard/cmd" and not event["payload"]
                            for event in lines(observer)[start:]
                        )
                    )
                    requests = lines(api)[previous:]
                    assert requests == step["requests"], requests
                    previous += len(requests)
                    section = "stats" if step["payload"]["cmd"] == "push-stats" else "status"
                    expected = {}
                    if whole:
                        expected[f"adguard/{section}"] = SCENARIO[section]
                    if keys:
                        expected.update(flatten(SCENARIO[section], f"adguard/{section}"))
                    actual = {}
                    for event in lines(observer)[start:]:
                        assert event["qos"] == 0 and not event["retain"], event
                        topic = event["topic"]
                        if topic == "adguard/cmd":
                            continue
                        actual[topic] = json.loads(event["payload"]) if topic == f"adguard/{section}" else event["payload"]
                    assert actual == expected, (actual, expected)
                if whole and keys:
                    before_invalid = len(lines(api))
                    docker("exec", broker, "mosquitto_pub", "-h", "localhost", "-t", "adguard/cmd", "-m", "{")
                    if expect_legacy_parse_failure:
                        wait_for(lambda: docker("inspect", "-f", "{{.State.Running}}", bridge).stdout.strip() == "false")
                        assert "SyntaxError" in docker("logs", bridge).stderr
                        assert len(lines(api)) == before_invalid
                        print("Legacy process exit on malformed JSON reproduced")
                    else:
                        docker("exec", broker, "mosquitto_pub", "-h", "localhost", "-t", "adguard/cmd", "-m", '{"cmd":"push-status"}')
                        wait_for(lambda: len(lines(api)) > before_invalid)
                        assert lines(api)[before_invalid:] == [{"method": "GET", "path": "/control/status"}]
                        assert docker("exec", bridge, *readycheck).returncode == 0
                docker("rm", "-f", bridge)
                time.sleep(0.2)  # Drain the previous client's last will before the next case.
                print(f"AdGuard commands passed (whole={whole}, keys={keys})")
            docker("rm", "-f", observer)
        except (AssertionError, subprocess.SubprocessError):
            logs = docker("logs", bridge, check=False)
            print(logs.stdout + logs.stderr)
            raise
        finally:
            docker("rm", "-f", bridge, observer, api, broker, check=False)
            docker("network", "rm", network)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image")
    parser.add_argument("--fixture-image", default="adguard-node:baseline")
    parser.add_argument("--native-readycheck", metavar="BINARY")
    parser.add_argument("--expect-legacy-parse-failure", action="store_true")
    args = parser.parse_args()
    probe = (
        [args.native_readycheck, "--readycheck"]
        if args.native_readycheck
        else ["node", "readycheck.cjs"]
    )
    verify(args.image, probe, args.fixture_image, args.expect_legacy_parse_failure)
