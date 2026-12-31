"""Submit the reviewed I-067 sources. A dry check never requests credentials."""
import argparse
import csv
import hashlib
import html
import http.client
import json
import os
from pathlib import Path
import re
import time
import unicodedata
from urllib.parse import urlencode, urlsplit

from zenodo_pack import DOI, REV, checked

BASE = "/api/deposit/depositions"
AGENT = "HLJOMR/1.0 (+https://github.com/kajisho5/hljomr; info@seventh-well.com)"


def require(test, message):
    if not test:
        raise ValueError(message)


class Transient(RuntimeError):
    """The remote state is uncertain. Only retry reads."""


class Client:
    def __init__(self, token):
        require(token, "Set ZENODO_TOKEN in the repository Actions secrets")
        self.token = token
        self.next_request = 0

    def request(self, method, path, payload=None):
        for attempt in range(4):
            try:
                return self._request(method, path, payload)
            except (Transient, OSError, http.client.HTTPException) as error:
                if method != "GET" or attempt == 3:
                    raise
                print("Transient read failure", type(error).__name__, flush=True)
                time.sleep(5 * 2**attempt)

    def _request(self, method, path, payload):
        binary = isinstance(payload, bytes)
        body = payload if binary or payload is None else json.dumps(payload).encode()
        headers = {"User-Agent": AGENT, "Authorization": "Bearer " + self.token,
                   "Content-Type": "application/octet-stream" if binary else "application/json"}
        # One fixed TLS host. No redirects, no credentials in URLs or error bodies.
        time.sleep(max(0, self.next_request - time.monotonic()))
        self.next_request = time.monotonic() + 1.25
        conn = http.client.HTTPSConnection("zenodo.org", timeout=90)
        try:
            conn.request(method, path, body=body, headers=headers)
            response = conn.getresponse()
            if response.status in (500, 502, 503, 504):
                raise Transient(f"Zenodo returned HTTP {response.status} for {method}")
            if response.status not in (200, 201, 202):
                raise RuntimeError(f"Zenodo returned HTTP {response.status} for {method}. "
                                   "Inspect the account before resuming. No automatic retry.")
            return json.loads(response.read())
        finally:
            conn.close()


def existing(client):
    deposits = {}
    for page in range(1, 1001):
        if page > 1:
            time.sleep(2.2)
        query = urlencode(dict(size=100, page=page, all_versions=1))
        rows = client.request("GET", BASE + "?" + query)
        require(isinstance(rows, list), "Unexpected response to account query")
        for row in rows:
            key = int(row["id"])
            require(key not in deposits, "Account changed while listing deposits")
            deposits[key] = row
        if len(rows) < 100:
            break
    else:
        raise ValueError("Incomplete list of deposits")
    # Exclude unrelated accounts, even if the supplied token is valid.
    require(any(r.get("submitted") and r.get("doi", "").lower() == DOI
                for r in deposits.values()), "Collection DOI missing from this account")
    return list(deposits.values())


def title_key(title):
    return unicodedata.normalize("NFC", html.unescape(title)).replace("’", "'")


def validate_metadata(meta, expected):
    title = meta.get("title") or ""
    if title != expected["title"] and "(ODA)" in title and len(title) < 100:
        print("ODA title character codes", [ord(c) for c in title if not c.isalnum()], flush=True)
    require(title_key(title) == title_key(expected["title"]), "Changed deposit title")
    for field in ("version", "upload_type", "access_right"):
        require(meta.get(field) == expected[field], "Changed deposit " + field)
    # Zenodo legacy responses map SPDX Apache-2.0 to "apache2.0".
    license_id = meta.get("license")
    if isinstance(license_id, dict):
        license_id = license_id.get("id")
    require(str(license_id).lower() in ("apache-2.0", "apache2.0"), "Unexpected license")
    require([c.get("name") for c in meta.get("creators", [])] == ["Kajiyama, Shogo"], "Unexpected creator")
    require(REV in meta.get("description", ""), "Unexpected source revision")
    require(any(r.get("relation") == "isPartOf" and r.get("identifier") == DOI
                for r in meta.get("related_identifiers", [])), "Missing collection relation")


def matches(rows, code, meta):
    found = []
    for row in rows:
        title = row.get("metadata", {}).get("title", "") or row.get("title", "")
        if title == meta["title"] or ("hljomr" in title.lower() and f"({code})" in title.upper()):
            validate_metadata(row["metadata"], meta)
            found.append(row)
    require(len(found) <= 1, "Conflicting records for " + code)
    return found[0] if found else None


def verify_file(files, filename, blob):
    require(len(files) == 1, "Expected exactly one uploaded file")
    f = files[0]
    require(f.get("filename", f.get("key")) == filename, "Wrong filename")
    require(int(f.get("filesize", f.get("size", -1))) == len(blob), "Wrong file size")
    # Zenodo's file API supplies an MD5 transport checksum. The source
    # inventory independently pins each archive using SHA-256.
    require(f["checksum"].removeprefix("md5:") == hashlib.md5(blob, usedforsecurity=False).hexdigest(),
            "Upload checksum mismatch")


def publish(client, code, meta, blob, record):
    filename = f"HLJOMR-{code}-I067.zip"
    if record is None:
        # Do not create again after an ambiguous response. The next run
        # will reconcile by account, title, collection and revision first.
        record = client.request("POST", BASE, {"metadata": meta})
    elif not record["submitted"]:
        # The search index omits the upload bucket. Read just this draft
        # from the deposits API before making any decision to write.
        record = client.request("GET", BASE + "/" + str(int(record["id"])))
    key = int(record["id"])
    path = BASE + "/" + str(key)
    print(code, "record", key, "state", record["state"], flush=True)
    validate_metadata(record["metadata"], meta)
    if not record["submitted"]:
        require(record.get("state") in ("unsubmitted", "inprogress"), "Review unfinished upload")
        if not record.get("files"):
            bucket = urlsplit(record["links"]["bucket"])
            require(bucket.scheme == "https" and bucket.netloc == "zenodo.org" and
                    re.fullmatch(r"/api/files/[0-9a-fA-F-]+", bucket.path), "Unexpected upload host or bucket")
            try:
                upload = client.request("PUT", bucket.path + "/" + filename, blob)
            except (Transient, OSError, http.client.HTTPException):
                time.sleep(10)
                ready = client.request("GET", path)
                if not ready.get("files"):
                    raise
                verify_file(ready["files"], filename, blob)
            else:
                verify_file([upload], filename, blob)
        record = client.request("GET", path)
        validate_metadata(record["metadata"], meta)
        verify_file(record["files"], filename, blob)
        require(not record["submitted"] and record["state"] in ("unsubmitted", "inprogress"), "Draft state changed")
        try:
            client.request("POST", path + "/actions/publish", {})
        except (Transient, OSError, http.client.HTTPException):
            # An accepted request may have lost its response.
            time.sleep(10)
        for delay in (1, 4, 10):
            time.sleep(delay)
            record = client.request("GET", path)
            if record.get("submitted") and record.get("state") == "done":
                break
    require(record["submitted"] and record["state"] == "done", "Publication is pending")
    validate_metadata(record["metadata"], meta)
    verify_file(record["files"], filename, blob)
    doi = record["doi"]
    require(re.fullmatch(r"10\.5281/zenodo\.\d+", doi) and doi not in
            {DOI, "10.5281/zenodo.25822863", "10.5281/zenodo.25822864"}, "Invalid component DOI")
    return doi


def refresh_accordion(client, record, meta, data):
    """Ask Zenodo to resync the exact same public record without a new version."""
    key = 25823780
    path = BASE + "/" + str(key)
    doi = "10.5281/zenodo.25823780"
    require(record is not None and int(record["id"]) == key, "Missing accordion record")
    original = client.request("GET", path)
    require(original["state"] == "done" and original["submitted"] and
            int(original["id"]) == key and original.get("doi") == doi, "Review accordion state")
    validate_metadata(original["metadata"], meta)
    verify_file(original["files"], "HLJOMR-ACC-I067.zip", data)
    client.request("POST", path + "/actions/edit", {})
    draft = client.request("GET", path)
    require(int(draft["id"]) == key and draft["submitted"] and draft["state"] == "inprogress",
            "Review edit state")
    require(draft["metadata"] == original["metadata"], "Edit changed metadata")
    verify_file(draft["files"], "HLJOMR-ACC-I067.zip", data)
    client.request("POST", path + "/actions/publish", {})
    result = client.request("GET", path)
    require(int(result["id"]) == key and result["submitted"] and result["state"] == "done"
            and result["metadata"] == original["metadata"], "Review refreshed record")
    require(publish(client, "ACC", meta, data, result) == doi, "Review refreshed DOI")
    print("ACC https://doi.org/" + doi, flush=True)


def reconcile(rows, items, selected, known):
    """Require previously observed records to be present in the owner listing."""
    require(set(known) <= set(items), "Unknown checkpoint code")
    require(len(set(known.values())) == len(known), "Repeated checkpoint ID")
    pending = []
    for code, (meta, data) in items.items():
        if selected not in ("ALL", code):
            continue
        record = matches(rows, code, meta)
        if code in known:
            require(record is not None and int(record["id"]) == known[code],
                    "Previously observed deposit missing or changed for " + code)
        pending.append((code, meta, data, record))
    # Already published entries need no further requests. Persist these first.
    return sorted(pending, key=lambda p: not (p[3] or {}).get("submitted", False))


def checkpoint(value):
    known = {}
    for entry in value.split():
        require(re.fullmatch(r"[A-Z0-9]{3}=[1-9][0-9]{0,14}", entry), "Invalid checkpoint")
        code, number = entry.split("=")
        require(code not in known, "Duplicate checkpoint code")
        known[code] = int(number)
    return known


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--publish", help="One catalog code or ALL")
    parser.add_argument("--known", default="", help="Space-separated prior CODE=deposit_id pairs")
    parser.add_argument("--refresh-accordion", action="store_true")
    args = parser.parse_args()
    require(not args.refresh_accordion or args.publish == "ACC", "Specify ACC only")
    known = checkpoint(args.known)
    items = checked()
    require(set(known) <= set(items), "Unknown checkpoint code")
    if not args.publish:
        print(f"Validated {len(items)} archives and metadata sets. No requests sent.")
        return
    require(args.publish == "ALL" or args.publish in items, "Unknown instrument")
    client = Client(os.environ.get("ZENODO_TOKEN"))
    rows = existing(client)
    pending = reconcile(rows, items, args.publish, known)
    if args.refresh_accordion:
        _, meta, data, record = pending[0]
        refresh_accordion(client, record, meta, data)
        return
    deadline = time.monotonic() + 270 * 60
    seen = set()
    deferred = []
    consecutive = 0
    with Path("published.csv").open("w", newline="", encoding="utf-8") as f:
        report = csv.writer(f)
        report.writerow(["id", "version_doi", "collection_doi", "sha256"])
        for code, meta, data, record in pending:
            if time.monotonic() >= deadline:
                raise RuntimeError("Time budget reached. Reconcile before resuming.")
            print("Checking", code, flush=True)
            try:
                doi = publish(client, code, meta, data, record)
            except (Transient, OSError, http.client.HTTPException) as error:
                print("Unconfirmed", code, type(error).__name__, flush=True)
                deferred.append(code)
                consecutive += 1
                if consecutive >= 3:
                    raise RuntimeError("Repeated service failures. Stop and reconcile.") from error
                time.sleep(10)
                continue
            consecutive = 0
            require(doi not in seen, "Duplicated DOI")
            seen.add(doi)
            report.writerow([code, doi, DOI, hashlib.sha256(data).hexdigest()])
            f.flush()
            print(code, "https://doi.org/" + doi, flush=True)
            if len(seen) % 10 == 0 and os.environ.get("GITHUB_ACTIONS") == "true":
                print(f"::notice::{len(seen)} confirmed DOI receipts", flush=True)
    if deferred:
        raise RuntimeError("Review unconfirmed records before resuming: " + ", ".join(deferred))


if __name__ == "__main__":
    main()
