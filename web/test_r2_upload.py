import json
from hashlib import md5
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock

from r2_upload import upload


class UploadTest(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.data = b"model"
        (self.root / "part.glb").write_bytes(self.data)
        (self.root / "catalog.json").write_text(json.dumps({"release": "v0.1.3"}))
        (self.root / "SHA256SUMS").write_text("a  catalog.json\nb  part.glb\n")
        self.client = Mock()
        self.objects = []
        self.client.get_paginator.return_value.paginate.return_value = [
            {"Contents": self.objects}
        ]
        self.client.put_object.side_effect = lambda **kw: {
            "ETag": md5(kw["Body"], usedforsecurity=False).hexdigest()
        }

    def publish(self):
        upload(self.client, self.root, "v0.1.3", {".glb": "model/gltf-binary"})

    def test_catalog_is_last(self):
        self.publish()
        requests = [call.kwargs for call in self.client.put_object.call_args_list]
        self.assertEqual(
            [r["Key"] for r in requests],
            ["v0.1.3/part.glb", "v0.1.3/SHA256SUMS", "v0.1.3/catalog.json"],
        )
        self.assertTrue(all(r["IfNoneMatch"] == "*" for r in requests))
        self.assertEqual(requests[0]["ContentType"], "model/gltf-binary")

    def test_conflict_stops_publication(self):
        self.objects.append({"Key": "v0.1.3/part.glb", "ETag": "different"})
        with self.assertRaisesRegex(ValueError, "Conflicting"):
            self.publish()
        self.client.put_object.assert_not_called()

    def test_upload_rejects_corrupt_receipt(self):
        self.client.put_object.side_effect = None
        self.client.put_object.return_value = {"ETag": "wrong"}
        with self.assertRaisesRegex(ValueError, "checksum"):
            self.publish()
        self.client.put_object.assert_called_once()
