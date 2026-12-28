"""Upload installers to GitLab and publish only a verified, complete set."""
import hashlib
import json
import os
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import Request, urlopen

project = f"{os.environ['CI_API_V4_URL']}/projects/{os.environ['CI_PROJECT_ID']}"
tag = os.environ["CI_COMMIT_TAG"]
version = tag.removeprefix("v")
package = f"/packages/generic/altego2/{version}"
dist = Path("dist")


def request(path, method="GET", data=None):
    headers = {"JOB-TOKEN": os.environ["CI_JOB_TOKEN"]}
    if method == "PUT":
        headers["Content-Type"] = "application/octet-stream"
        headers["Content-Length"] = str(os.fstat(data.fileno()).st_size)
    elif method == "POST":
        headers["Content-Type"] = "application/json"
        data = json.dumps(data).encode()
    return urlopen(Request(project + path, data, headers, method=method), timeout=600)


def checksum(path):
    try:
        with request(path) as response:
            return hashlib.file_digest(response, "sha256").hexdigest()
    except HTTPError as error:
        if error.code != 404:
            raise
        return None


def changes():
    """The section of CHANGELOG.md for this version, without its heading."""
    sections = Path("CHANGELOG.md").read_text().split("\n## ")
    for section in sections[1:]:
        heading, _, body = section.partition("\n")
        if heading.split()[0] == version:
            return body.strip()
    raise ValueError(f"CHANGELOG.md has no section for {version}")


def main():
    notes = changes()
    sums = dist / "SHA256SUMS"
    manifests = [sums, dist / "SHA256SUMS-macos"]
    files = {}
    for manifest in manifests:
        for line in manifest.read_text().splitlines():
            digest, name = line.split()
            if name in files:
                raise ValueError(f"Duplicate package: {name}")
            files[name] = digest
    expected = {f"AltEgo2-{version}-{suffix}" for suffix in (
        "windows-x64-setup.exe", "linux-amd64.deb", "linux-x86_64.rpm", "linux-x86_64.AppImage",
        "macos-arm64.app.tar.gz", "macos-arm64.dmg",
    )}
    if set(files) != expected:
        raise ValueError(f"Unexpected packages for {tag}")
    sums.write_text("".join(f"{digest}  {name}\n" for name, digest in files.items()))
    files[sums.name] = hashlib.sha256(sums.read_bytes()).hexdigest()
    links = []
    for name, digest in files.items():
        path = f"{package}/{name}"
        existing = checksum(path)
        if existing is None:
            with (dist / name).open("rb") as data, request(path, "PUT", data):
                pass
            existing = checksum(path)
        if existing != digest:
            raise RuntimeError(f"Missing or different package file: {name}")
        print("Verified", name, digest, flush=True)
        links.append({"name": name, "url": project + path,
                      "direct_asset_path": "/" + name, "link_type": "package"})

    payload = {
        "tag_name": tag,
        "name": f"AltEgo 2 {tag}",
        "description": (
            "Desktop release for Windows x64, Linux x86_64 and macOS on Apple silicon.\n\n"
            "On Windows, run the unsigned setup.exe installer. On Linux, choose "
            "the DEB, RPM or AppImage. On an Apple silicon Mac, open the DMG and drag "
            "AltEgo 2 into Applications. The Mac app is ad hoc signed and has not been "
            "notarized by Apple. SHA256SUMS contains the download checksums.\n\n"
            f"## Changes\n\n{notes}"
        ),
        "assets": {"links": links},
    }
    with request("/releases", "POST", payload) as response:
        print(json.load(response)["_links"]["self"])


if __name__ == "__main__":
    main()
