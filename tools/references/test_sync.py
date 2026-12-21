"""Provas sem rede. Executar da raiz com python -m unittest tools.references.test_sync."""

from dataclasses import replace
from pathlib import Path
import re
import tempfile
import unittest
from unittest.mock import patch

from tools.references import sync


class LibraryTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        base = Path(temp.name)
        self.library = base / "copies"
        upstream = base / "local"
        upstream.mkdir()
        sync.git(upstream, "init", "--quiet")
        self.enterContext(patch.object(sync.Source, "url", upstream.as_uri()))
        (upstream / "LICENSE").write_text("MIT\n")
        (upstream / "tree.gd").write_text("v1\n")
        self.commit(upstream)
        self.source = sync.Source("city", "example/tree", sync.git(upstream, "rev-parse", "HEAD"),
                                  "MIT", ["LICENSE"], "Árvore", ["tree.gd"])
        self.target = self.library / "city/tree"
        (upstream / "tree.gd").write_text("v2\n")
        self.commit(upstream)

    @staticmethod
    def commit(path):
        sync.git(path, "add", "--", "LICENSE", "tree.gd")
        sync.git(path, "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")

    def test_pinned_revision_repeat_and_offline(self):
        self.assertEqual(sync.sync(self.source, self.library), "BAIXADO")
        self.assertEqual((self.target / "tree.gd").read_text(), "v1\n")
        (self.library.parent / "local").rename(self.library.parent / "offline")
        self.assertEqual(sync.sync(self.source, self.library), "OK")
        self.assertEqual(sync.sync(self.source, self.library, check_only=True), "OK")

    def test_check_does_not_download(self):
        with self.assertRaisesRegex(ValueError, "ausente"):
            sync.sync(self.source, self.library, check_only=True)
        self.assertFalse(self.library.exists())

    def test_preserve_changed_and_untracked_files(self):
        sync.sync(self.source, self.library)
        for name in ("tree.gd", "notes.md"):
            path = self.target / name
            path.write_text("personal")
            with self.assertRaisesRegex(ValueError, "alterações"):
                sync.sync(self.source, self.library)
            self.assertEqual(path.read_text(), "personal")
            if name == "tree.gd":
                path.write_text("v1\n")

    def test_reject_drift_and_different_origin(self):
        sync.sync(self.source, self.library)
        with self.assertRaisesRegex(ValueError, "Revisão"):
            sync.sync(replace(self.source, revision="a" * 40), self.library)
        sync.git(self.target, "remote", "set-url", "origin", "https://example.invalid/fork")
        with self.assertRaisesRegex(ValueError, "Origem"):
            sync.sync(self.source, self.library)

    def test_missing_evidence_never_publishes_partial_clone(self):
        for field in ("notices", "files"):
            source = replace(self.source, **{field: ["absent.txt"]})
            with self.assertRaisesRegex(ValueError, "ausente"):
                sync.sync(source, self.library)
            self.assertFalse(self.target.exists())

    def test_preserve_unrelated_folder(self):
        self.target.mkdir(parents=True)
        marker = self.target / "notes.md"
        marker.write_text("keep")
        with self.assertRaisesRegex(ValueError, "pasta"):
            sync.sync(self.source, self.library)
        self.assertEqual(marker.read_text(), "keep")


class CatalogTests(unittest.TestCase):
    def test_manifest(self):
        self.assertTrue(sync.catalog())

    def test_reading_notes_use_manifest_pins(self):
        # A ficha precisa apontar para o mesmo arquivo que --check valida, mesmo sem clones.
        notes = sync.HERE.parents[1] / "ag" / "references"
        pinned = {
            f"https://github.com/{source.project}/blob/{source.revision}/{path}"
            for source in sync.catalog()
            for path in source.files + source.notices
        }
        links = re.compile(r"\]\((https://github\.com/[^)\s]+/blob/[^)\s]+)\)")
        cited = set()
        for note in notes.glob("*.md"):
            for url in links.findall(note.read_text("utf-8")):
                with self.subTest(note=note.name, url=url):
                    self.assertIn(url.partition("#")[0], pinned)
                cited.add(url)
        self.assertTrue(cited, f"Nenhuma referência de código em {notes}")

    def test_validate_paths_and_pins(self):
        source = sync.catalog()[0]
        for values in (dict(group=".."), dict(project="other/a/b"), dict(revision="main"),
                       dict(files=["../config"]), dict(notices=["C:/root"]), dict(license="")):
            with self.subTest(values=values), self.assertRaises(ValueError):
                replace(source, **values).validate()
