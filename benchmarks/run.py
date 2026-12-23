"""Builds the benchmark programs, checks the signature of their orders, times them and prints a table.

usage: python3 run.py [--rounds N] [--seconds S]

--rounds N   how often each program runs, at least 2. The default is 6.
--seconds S  how long one case of one program runs. The default is 1.

Each round starts each program once, and the next round starts with another program, so a change of
the load on the machine reaches every client. A program prints the median of the calls of a case.
The table gives the median of these medians over the rounds, and their quartiles, in microseconds.

Needs Python 3.9 or newer and no package.
"""

import argparse
import hashlib
import hmac
import json
import os
import pathlib
import statistics
import subprocess

DIRECTORY = pathlib.Path(__file__).resolve().parent
PROGRAMS = ["bench-hfat-gate", "bench-gateio-rs", "bench-ccxt"]


def build(program):
    """The path of the program. A build of one package at a time keeps the features of its client."""
    finished = subprocess.run(
        ["cargo", "build", "--release", "--package", program, "--message-format", "json-render-diagnostics"],
        cwd=DIRECTORY, stdout=subprocess.PIPE, encoding="utf-8",
    )
    if finished.returncode != 0:
        raise SystemExit(f"{program}: the build failed")
    messages = (json.loads(line) for line in finished.stdout.splitlines() if line.startswith("{"))
    return next(m["executable"] for m in messages if m.get("executable") and m["target"]["name"] == program)


def check_signature(program, executable):
    """Computes the signature of the order that the program sent, and compares it with the sent one."""
    output = subprocess.run([executable, "check"], stdout=subprocess.PIPE, check=True).stdout.decode("utf-8")
    secret, request = output.split("\n", 1)
    head, body = request.split("\r\n\r\n", 1)
    lines = head.split("\r\n")
    method, target, _ = lines[0].split(" ")
    headers = {name.lower(): value.strip() for name, value in (line.split(":", 1) for line in lines[1:])}
    path, _, query = target.partition("?")
    body_hash = hashlib.sha512(body.encode()).hexdigest()
    text = "\n".join([method, path, query, body_hash, headers["timestamp"]])
    expected = hmac.new(secret.encode(), text.encode(), hashlib.sha512).hexdigest()
    if headers["sign"] != expected:
        raise SystemExit(f"{program}: the signature of the order is wrong")
    print(f"{program}: the signature of the order is correct", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--rounds", type=int, default=6)
    parser.add_argument("--seconds", type=float, default=1.0)
    arguments = parser.parse_args()
    if arguments.rounds < 2:
        parser.error("--rounds must be at least 2")

    executables = {program: build(program) for program in PROGRAMS}
    for program, executable in executables.items():
        check_signature(program, executable)

    environment = dict(os.environ, BENCH_SECONDS=str(arguments.seconds))
    medians = {}
    for number in range(arguments.rounds):
        first = number % len(PROGRAMS)
        for program in PROGRAMS[first:] + PROGRAMS[:first]:
            output = subprocess.run(
                [executables[program]], env=environment, stdout=subprocess.PIPE, encoding="utf-8", check=True
            ).stdout
            for line in output.splitlines():
                row = json.loads(line)
                medians.setdefault((row["case"], row["client"]), []).append(row["median_nanoseconds"] / 1000)

    print(f"\n{'case':16} {'client':30} {'median us':>10}  quartiles")
    for (case, client), values in sorted(medians.items()):
        low, _, high = statistics.quantiles(values, n=4)
        print(f"{case:16} {client:30} {statistics.median(values):10.0f}  {low:.0f} to {high:.0f}")


if __name__ == "__main__":
    main()
