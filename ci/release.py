"""Upload installers to GitLab and publish only a verified, complete set."""
import hashlib
import json
import os
from pathlib import Path
import sys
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


def main(action):
    sums = dist / "SHA256SUMS"
    files = {name: digest for digest, name in
             (line.split() for line in sums.read_text().splitlines())}
    expected = {f"AltEgo2-{version}-{suffix}" for suffix in (
        "windows-x64-setup.exe", "linux-amd64.deb", "linux-x86_64.rpm", "linux-x86_64.AppImage"
    )}
    if set(files) != expected:
        raise ValueError(f"Unexpected packages for {tag}")
    files[sums.name] = hashlib.sha256(sums.read_bytes()).hexdigest()
    links = []
    for name, digest in files.items():
        path = f"{package}/{name}"
        existing = checksum(path)
        if action == "upload" and existing is None:
            with (dist / name).open("rb") as data, request(path, "PUT", data):
                pass
            existing = checksum(path)
        if existing != digest:
            raise RuntimeError(f"Missing or different package file: {name}")
        print("Verified", name, digest, flush=True)
        links.append({"name": name, "url": project + path,
                      "direct_asset_path": "/" + name, "link_type": "package"})

    if action == "publish":
        payload = {
            "tag_name": tag,
            "name": f"AltEgo 2 {tag}",
            "description": (
                "Desktop release for Windows x64 and Linux x86_64.\n\n"
                "On Windows, run the unsigned setup.exe installer. On Linux, choose "
                "the DEB, RPM or AppImage. SHA256SUMS contains the download checksums."
            ),
            "assets": {"links": links},
        }
        with request("/releases", "POST", payload) as response:
            print(json.load(response)["_links"]["self"])


if __name__ == "__main__":
    main(sys.argv[1])
