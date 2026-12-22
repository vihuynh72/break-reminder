"""Writes the licence texts of every crate built into the game.

    python3 third-party/notices.py OUTPUT

A crate's text is the licence files it ships. One that ships none takes those
of a crate from the same repository, else those kept in the folder here named
after the repository. A crate with none of these stops the run.
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
# A font's licence is named after it, as in FiraMono-LICENSE.
NAMES = re.compile(r"(?i)licen[sc]e|^(copying|copyright|notice|ofl\b)")


def linked(meta, root_name):
    """The registry crates reached from `root_name` by normal dependencies."""
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo = [i for i, p in packages.items() if p["name"] == root_name]
    seen = set(todo)
    while todo:
        for dep in nodes[todo.pop()]["deps"]:
            if dep["pkg"] not in seen and any(k["kind"] is None for k in dep["dep_kinds"]):
                seen.add(dep["pkg"])
                todo.append(dep["pkg"])
    crates = [packages[i] for i in seen if packages[i]["source"]]
    return sorted(crates, key=lambda p: (p["name"], p["version"]))


def licence_files(folder):
    """The licence files anywhere under `folder`."""
    return sorted(
        os.path.join(path, name)
        for path, _, names in os.walk(folder)
        for name in names
        if NAMES.search(name) and not name.endswith(".rs")
    )


def repository(crate):
    return (crate["repository"] or "").rstrip("/").removesuffix(".git").lower()


def main(out):
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--filter-platform", "aarch64-apple-darwin"],
        cwd=os.path.join(HERE, "..", "game")))
    crates = linked(meta, "pitstop-game")
    own = {c["id"]: licence_files(os.path.dirname(c["manifest_path"])) for c in crates}
    texts, missing = {}, []
    for crate in crates:
        repo = repository(crate)
        files = own[crate["id"]]
        if not files and repo:
            files = next((own[c["id"]] for c in crates if own[c["id"]] and repository(c) == repo), [])
        if not files and repo:
            files = licence_files(os.path.join(HERE, repo.rsplit("/", 1)[-1]))
        if not files:
            missing.append(f"{crate['name']} {crate['version']} ({crate['license']}, {repo})")
        for path in files:
            with open(path, encoding="utf-8", errors="replace") as file:
                text = file.read().strip()
            # Copies that differ only in wrapping or line ends are one text.
            entry = texts.setdefault(" ".join(text.split()), (text, []))
            entry[1].append(f"{crate['name']} {crate['version']}")
    if missing:
        sys.exit("notices.py: no licence text for:\n  " + "\n  ".join(missing))
    with open(out, "w", encoding="utf-8") as file:
        file.write("Third-party software built into the Pit Stop game\n")
        for text, names in texts.values():
            names = ", ".join(dict.fromkeys(names))
            file.write(f"\n{'=' * 72}\n{names}\n{'=' * 72}\n\n{text}\n")
    print(f"{out}: {len(crates)} crates, {len(texts)} texts")


if __name__ == "__main__":
    main(sys.argv[1])
