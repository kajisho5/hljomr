"""Simulated API only. These tests never send requests."""
import hashlib
import unittest
from unittest.mock import Mock, patch

from zenodo_register import DOI, REV, existing, matches, publish, verify_file

META = dict(title="HLJOMR — Cello (VCL), physical model", version="I-067", upload_type="software",
            access_right="open", license="apache-2.0", description=REV,
            creators=[{"name": "Kajiyama, Shogo"}],
            related_identifiers=[dict(relation="isPartOf", identifier=DOI)])
DATA = b"sample archive"
FILE = dict(filename="HLJOMR-VCL-I067.zip", filesize=len(DATA),
            checksum=hashlib.md5(DATA, usedforsecurity=False).hexdigest())
DRAFT = dict(metadata=META, id=123, state="inprogress", submitted=False, files=[],
             links={"bucket": "https://zenodo.org/api/files/abcd-1234"})
READY = dict(DRAFT, files=[FILE])
DONE = dict(READY, state="done", submitted=True, doi="10.5281/zenodo.123")


class TestDeposits(unittest.TestCase):
    def setUp(self):
        sleep = patch("zenodo_register.time.sleep")
        sleep.start()
        self.addCleanup(sleep.stop)

    def test_read_retry_and_isolated_failure(self):
        from zenodo_register import Client
        c = Client("simulated")
        c._request = Mock(side_effect=[TimeoutError(), DONE])
        self.assertEqual(c.request("GET", "/api/deposit/depositions/123"), DONE)
        c._request = Mock(side_effect=[TimeoutError(), DONE])
        with self.assertRaises(TimeoutError):
            c.request("POST", "/api/deposit/depositions", {})
        self.assertEqual(c._request.call_count, 1)

    def test_lost_response_only_reconciles_by_reading(self):
        client = Mock()
        client.request.side_effect = [DRAFT, TimeoutError(), READY, READY, TimeoutError(), DONE]
        self.assertEqual(publish(client, "VCL", META, DATA, None), DONE["doi"])
        self.assertEqual([c.args[0] for c in client.request.call_args_list],
                         ["POST", "PUT", "GET", "GET", "POST", "GET"])

    def test_checkpoint_format(self):
        from zenodo_register import checkpoint
        self.assertEqual(checkpoint("VCL=123 ACC=456"), {"VCL": 123, "ACC": 456})
        for value in ("VCL=0", "VCL=1 VCL=2", "VCL=123;", "VCL=+1", "ALL"):
            with self.assertRaises(ValueError):
                checkpoint(value)

    def test_checkpoint_prevents_recreating_missing_deposit(self):
        from zenodo_register import reconcile
        sample = {"VCL": (META, DATA)}
        prior = 123
        for rows in ([], [dict(DONE, id=456)]):
            with self.assertRaises(ValueError):
                reconcile(rows, sample, "ALL", {"VCL": prior})
        self.assertEqual(reconcile([DRAFT], sample, "ALL", {"VCL": prior})[0][3], DRAFT)
        self.assertEqual(reconcile([DONE], sample, "ALL", {"VCL": prior})[0][3], DONE)
        self.assertEqual(reconcile([], sample, "VCL", {})[0][3], None)

    def test_encoded_titles(self):
        from zenodo_register import validate_metadata
        expected = dict(META, title="HLJOMR — Oboe d’amore (ODA), physical model")
        for mark in ("’", "&#x27;", "&#x2019;", "'", "&rsquo;"):
            validate_metadata(dict(expected, title=expected["title"].replace("’", mark)), expected)
        with self.assertRaises(ValueError):
            validate_metadata(dict(expected, title=expected["title"].replace("ODA", "OBO")), expected)

    def test_resync_existing_accordion_only(self):
        from zenodo_register import refresh_accordion
        meta = dict(META, title="HLJOMR — Accordion (ACC), physical model")
        record = dict(DONE, id=25823780, doi="10.5281/zenodo.25823780", metadata=meta,
                      files=[dict(FILE, filename="HLJOMR-ACC-I067.zip")])
        draft = dict(record, state="inprogress")
        client = Mock()
        with self.assertRaises(ValueError):
            refresh_accordion(client, DONE, meta, DATA)
        client.request.assert_not_called()
        client.request.side_effect = [record, {}, dict(draft, metadata=META)]
        with self.assertRaises(ValueError):
            refresh_accordion(client, record, meta, DATA)
        self.assertEqual(client.request.call_count, 3)
        client.reset_mock()
        client.request.side_effect = [record, {}, draft, {}, record]
        refresh_accordion(client, record, meta, DATA)
        self.assertEqual([c.args[1].split("/")[-1] for c in client.request.call_args_list
                          if c.args[0] == "POST"], ["edit", "publish"])

    def test_publish(self):
        client = Mock()
        client.request.side_effect = [DRAFT, FILE, READY, {}, DONE]
        self.assertEqual(publish(client, "VCL", META, DATA, None), DONE["doi"])
        self.assertEqual([c.args[0] for c in client.request.call_args_list],
                         ["POST", "PUT", "GET", "POST", "GET"])

    def test_zenodo_legacy_response(self):
        for identifier in ("apache2.0", {"id": "apache-2.0"}):
            draft = dict(DRAFT, state="unsubmitted", metadata=dict(META, license=identifier))
            ready = dict(draft, files=[FILE])
            client = Mock()
            client.request.side_effect = [draft, FILE, ready, {}, DONE]
            self.assertEqual(publish(client, "VCL", META, DATA, dict(draft, links={})), DONE["doi"])
            self.assertEqual(client.request.call_args_list[1].args[0], "PUT")
        for identifier in ("apache", "apache-1.0", None, {"id": "cc-by-4.0"}):
            with self.assertRaises(ValueError):
                matches([dict(DRAFT, metadata=dict(META, license=identifier))], "VCL", META)

    def test_resume(self):
        client = Mock()
        client.request.side_effect = [READY, READY, {}, DONE]
        publish(client, "VCL", META, DATA, READY)
        self.assertEqual(client.request.call_count, 4)
        client.reset_mock()
        self.assertEqual(publish(client, "VCL", META, DATA, DONE), DONE["doi"])
        client.request.assert_not_called()

    def test_wrong_account(self):
        client = Mock()
        client.request.return_value = [DONE]
        with self.assertRaises(ValueError):
            existing(client)
        client.request.return_value = [dict(DONE, doi=DOI)]
        self.assertEqual(len(existing(client)), 1)

    def test_ambiguous_or_changed(self):
        for rows in ([DONE, READY], [dict(DONE, metadata=dict(META, version="other"))],
                     [dict(DRAFT, metadata=dict(META, related_identifiers=[]))]):
            with self.assertRaises(ValueError):
                matches(rows, "VCL", META)

    def test_altered_file(self):
        for files in ([], [FILE, FILE], [dict(FILE, checksum="wrong")], [dict(FILE, filename="other")]):
            with self.assertRaises(ValueError):
                verify_file(files, FILE["filename"], DATA)

    def test_no_untrusted_upload_or_ambiguous_retry(self):
        client = Mock()
        client.request.return_value = dict(DRAFT, links={"bucket": "https://invalid.example"})
        with self.assertRaises(ValueError):
            publish(client, "VCL", META, DATA, DRAFT)
        self.assertEqual(client.request.call_count, 1)
        self.assertEqual(client.request.call_args.args[0], "GET")
        client.reset_mock()
        client.request.assert_not_called()
        client.request.side_effect = TimeoutError()
        with self.assertRaises(TimeoutError):
            publish(client, "VCL", META, DATA, None)
        self.assertEqual(client.request.call_count, 1)

    def test_dont_count_reservations_or_reuse_collection(self):
        for record in (READY, dict(DONE, doi=DOI)):
            client = Mock()
            client.request.side_effect = [record, record, {}, record, record, record]
            with self.assertRaises(ValueError):
                publish(client, "VCL", META, DATA, record)


if __name__ == "__main__":
    unittest.main()
