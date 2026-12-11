"""Live Windows terminal smoke for the guided-setup wizard (L3).

Drives `applyos-rs setup --project` inside a real Windows ConPTY via
pywinpty, answering each prompt when its text appears. CI (push) cannot do
this — it has no PTY harness — so this runs only from the manual-dispatch
`Windows PTY smoke` workflow. Exit 0 only if profile.json is written with
the expected fields.

Usage: python scripts/windows_pty_smoke.py <path-to-applyos-rs.exe> <workdir>
"""

import json
import os
import queue
import sys
import threading
import time

PROMPTS = [
    ("Your full name", "Arjun Mehta"),
    ("Email address", "arjun@example.com"),
    ("Phone (optional", ""),
    ("Preferred work location", "Hyderabad"),
    ("Your stage", "student"),
    ("Graduation year", "2027"),
    ("Degree, e.g.", "B.Tech CSE"),
    ("College / university", "Example Institute"),
    ("Skills, comma-separated", "Python,SQL"),
    ("Minimum monthly stipend", ""),
    ("One-line summary", "CS student interested in backend roles"),
    ("Role or project name", ""),
    ("Save this profile?", ""),
]


def main() -> int:
    # The stipend prompt contains '₹', which cp1252 consoles cannot encode.
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
    if len(sys.argv) != 3:
        print("usage: windows_pty_smoke.py <applyos-rs.exe> <workdir>", file=sys.stderr)
        return 2
    exe, workdir = sys.argv[1], sys.argv[2]
    os.makedirs(workdir, exist_ok=True)
    from winpty import PtyProcess

    proc = PtyProcess.spawn([exe, "setup", "--project"], cwd=workdir, dimensions=(40, 140))
    chunks: "queue.Queue[str]" = queue.Queue()

    def reader() -> None:
        while True:
            try:
                data = proc.read(4096)
            except Exception:
                return
            if not data:
                return
            chunks.put(data)

    thread = threading.Thread(target=reader, daemon=True)
    thread.start()

    seen = ""
    idx = 0
    deadline = time.time() + 180
    last_send = 0.0
    while time.time() < deadline:
        try:
            data = chunks.get(timeout=1.0)
            seen += data
            sys.stdout.write(data)
            sys.stdout.flush()
        except queue.Empty:
            pass
        if idx < len(PROMPTS):
            needle, answer = PROMPTS[idx]
            # Answer once the prompt text has appeared and output went quiet.
            if needle in seen and time.time() - last_send > 0.8:
                proc.write(answer + "\r")
                print(f"\n[pty-smoke] answered prompt {idx + 1}/{len(PROMPTS)}: {needle!r} -> {answer!r}")
                last_send = time.time()
                idx += 1
                seen = ""
        if not proc.isalive():
            break
    else:
        proc.terminate()
        print("\n[pty-smoke] FAIL: timed out waiting for wizard", file=sys.stderr)
        return 1

    # Drain the exit code.
    exit_code = None
    for _ in range(50):
        if not proc.isalive():
            exit_code = proc.wait()
            break
        time.sleep(0.2)
    print(f"\n[pty-smoke] wizard exited with code {exit_code}")
    if exit_code != 0:
        print("[pty-smoke] FAIL: non-zero exit", file=sys.stderr)
        return 1

    profile_path = os.path.join(workdir, ".applyos", "profile", "profile.json")
    if not os.path.exists(profile_path):
        print(f"[pty-smoke] FAIL: no profile at {profile_path}", file=sys.stderr)
        return 1
    profile = json.load(open(profile_path))
    print("[pty-smoke] profile.json:", json.dumps(profile, indent=2))
    checks = {
        "name": profile.get("name") == "Arjun Mehta",
        "email": profile.get("email") == "arjun@example.com",
        "stage": profile.get("stage") == "student",
        "location": profile.get("location") == "Hyderabad",
        "skills": set(profile.get("skills") or []) == {"Python", "SQL"},
    }
    failed = [k for k, v in checks.items() if not v]
    if failed:
        print(f"[pty-smoke] FAIL: profile mismatches: {failed}", file=sys.stderr)
        return 1
    print("[pty-smoke] PASS: guided setup completed over a real Windows PTY")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
