import json
import os
import sys


def main(command):
    if not command:
        print("usage: spawn.py <command> [arguments...]", file=sys.stderr)
        return 2
    actions = [
        (os.POSIX_SPAWN_OPEN, 1, os.devnull, os.O_WRONLY, 0),
        (os.POSIX_SPAWN_OPEN, 2, os.devnull, os.O_WRONLY, 0),
    ]
    pid = os.posix_spawnp(command[0], command, os.environ, file_actions=actions)
    _, status, usage = os.wait4(pid, 0)
    if os.waitstatus_to_exitcode(status) != 0:
        return 1
    scale = 1 if sys.platform == "darwin" else 1024
    print(json.dumps({"peak_rss_kib": usage.ru_maxrss * scale // 1024}, separators=(",", ":")))
    return 0


sys.exit(main(sys.argv[1:]))
