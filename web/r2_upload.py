"""Upload a verified registry using R2's S3 API, including large XYZ pyramids."""

import base64
from concurrent.futures import ThreadPoolExecutor
from hashlib import md5, sha256
import os

BUCKET = "mandatoryfun-assets"


def connect(account, token_id):
    import boto3
    from botocore.config import Config

    # Cloudflare account token IDs are access key IDs. Derive the secret locally
    # so the release workflow needs no second stored credential.
    token = os.environ["CLOUDFLARE_API_TOKEN"]
    return boto3.client(
        "s3",
        region_name="auto",
        endpoint_url=f"https://{account}.r2.cloudflarestorage.com",
        aws_access_key_id=token_id,
        aws_secret_access_key=sha256(token.encode()).hexdigest(),
        config=Config(
            max_pool_connections=64,
            retries={"mode": "standard", "max_attempts": 12},
            request_checksum_calculation="when_required",
            response_checksum_validation="when_required",
            s3={"addressing_style": "path"},
        ),
    )


def upload(client, root, tag, types):
    prefix = tag + "/"
    existing = {}
    pages = client.get_paginator("list_objects_v2").paginate(Bucket=BUCKET, Prefix=prefix)
    for page in pages:
        for obj in page.get("Contents", []):
            existing[obj["Key"][len(prefix):]] = obj["ETag"].strip('"')
    if "catalog.json" in existing:
        remote = client.get_object(Bucket=BUCKET, Key=prefix + "catalog.json")
        if remote["Body"].read() != (root / "catalog.json").read_bytes():
            raise ValueError(f"Version {tag} is already published")

    def send(name):
        path = root / name
        data = path.read_bytes()
        checksum = md5(data, usedforsecurity=False)
        etag = checksum.hexdigest()
        if name in existing:
            if existing[name] != etag:
                raise ValueError(f"Conflicting file at {prefix}{name}")
            return
        try:
            result = client.put_object(
                Bucket=BUCKET, Key=prefix + name, Body=data, IfNoneMatch="*",
                ContentType=types.get(path.suffix, "application/octet-stream"),
                CacheControl="public, max-age=31536000, immutable",
                ContentMD5=base64.b64encode(checksum.digest()).decode(),
            )
        except client.exceptions.ClientError as error:
            # A retry after a lost response can find the successfully stored file.
            if error.response["ResponseMetadata"]["HTTPStatusCode"] != 412:
                raise
            result = client.head_object(Bucket=BUCKET, Key=prefix + name)
        if result["ETag"].strip('"') != etag:
            raise ValueError(f"R2 checksum mismatch for {name}")

    # Bound outstanding tasks even with millions of tiles. The catalog is the
    # completion marker, so never send it if a data transfer failed.
    with (root / "SHA256SUMS").open() as sums, ThreadPoolExecutor(64) as pool:
        batch = []
        total = 0
        for line in sums:
            name = line.rstrip("\n").split("  ", 1)[1]
            if name == "catalog.json":
                continue
            batch.append(name)
            if len(batch) == 8192:
                list(pool.map(send, batch))
                total += len(batch)
                print(f"Verified {total} R2 objects", flush=True)
                batch.clear()
        list(pool.map(send, batch))
    send("SHA256SUMS")
    send("catalog.json")
