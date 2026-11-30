"""Safe synthetic inputs only: these tests also run on the wheel release runners."""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import zipfile

from docu_suite import AnalysisError, Document, EmulationOptions, InvalidPasswordError, pcode, vba, xlm


class DocumentTests(unittest.TestCase):
    def test_buffer_and_path_agree_and_input_is_owned(self):
        data = bytearray(br"{\rtf1\ansi report}")
        doc = Document.from_bytes(data, name="example.rtf")
        digest = sha256(data).hexdigest()
        with TemporaryDirectory() as directory:
            path = Path(directory, "example.rtf")
            path.write_bytes(data)
            self.assertEqual(Document.open(path).summary(), doc.summary())
        data[:] = b"changed"
        self.assertEqual(doc.summary().format, "rtf")
        self.assertEqual(doc.file_info(strict=True)["file"]["sha256"], digest)
        self.assertEqual(doc.vba_projects(), [])
        trace = doc.emulate(EmulationOptions(strict=True, strict_semantics=True))
        self.assertEqual(trace.records[0].status, "Load")
        self.assertEqual(trace.records[0].detail["DocumentLoad"]["format"], "rtf")
        self.assertEqual(list(trace.host_actions()), [])

    def test_errors_do_not_turn_into_empty_results(self):
        with self.assertRaises(FileNotFoundError):
            Document.open("absent-file.rtf")
        with self.assertRaises(TypeError):
            Document.from_bytes(100)
        with self.assertRaises(AnalysisError):
            xlm.parse_formula("=SUM(")

    def test_untrusted_embedding_names_are_not_paths(self):
        out = BytesIO()
        data = br"{\rtf1 example}"
        with zipfile.ZipFile(out, "w") as archive:
            archive.writestr("xl/embeddings/example.xls", data)
        child, = Document.from_bytes(out.getvalue(), name="book.xlsx").embedded_objects()
        self.assertEqual(child.location, "xl/embeddings/example.xls")
        self.assertEqual(child.data, data)
        self.assertEqual(Document.from_bytes(child.data).summary().format, "rtf")
        self.assertEqual(Document.from_bytes(br"{\rtf1{\object{\*\objdata 414243}}}").embedded_objects()[0].data, b"ABC")

    def test_password_verifier_and_stream_not_document(self):
        raw = bytes.fromhex("09040600000400013d112f00040059b30a9a0a000000")
        doc = Document.from_bytes(raw, name="book.xls")
        verifier = doc.encryption()
        self.assertEqual(verifier.scheme, "XLS XOR obfuscation")
        self.assertFalse(verifier.verify("incorrect"))
        self.assertEqual(doc.recover_password(["incorrect", "VelvetSweatshop"]), "VelvetSweatshop")
        self.assertIsInstance(verifier.decrypt_workbook_stream("VelvetSweatshop"), bytes)
        with self.assertRaises(InvalidPasswordError):
            doc.decrypt("incorrect")

    def test_compound_file_and_compiled_module(self):
        from fixture import vba_project

        doc = Document.from_bytes(vba_project(), name="vbaProject.bin")
        layout = doc.cfb_layout()
        self.assertEqual(layout["major_version"], 3)
        self.assertTrue(any(e["name"] == "Example" and e["reachable"] for e in layout["directory"]))
        self.assertTrue(any(e["object_type"] == 0 for e in layout["directory"]))
        self.assertEqual(doc.read_stream("/VBA/_VBA_PROJECT")[:2], bytes.fromhex("cc61"))
        project, = doc.vba_projects()
        module, = project.modules
        self.assertEqual(module.name, "Example")
        self.assertIn("AutoOpen", module.source)
        self.assertEqual(module.source_bytes.decode("ascii"), module.source)
        self.assertEqual(project.metadata()["form_controls"], [])
        cache = module.pcode()
        self.assertIsNotNone(cache)
        cache.validate()
        self.assertTrue(cache.disassemble())
        self.assertEqual(cache.instructions()["line_count"], 1)
        self.assertFalse(cache.source_labels_trusted)

    def test_raw_compiled_prefix_with_explicit_layout(self):
        layout = pcode.Layout(module_name="Example", module_kind="procedural",
                              stream_name="Example", version=0x97, vba_version=7, is_64bit=False,
                              big_endian=False, pcode_start=0, lines=(pcode.Line(0, 0, 2, 0),))
        self.assertEqual(pcode.decode(bytes.fromhex("6f00"), layout)["line_count"], 1)
        with self.assertRaises(AnalysisError):
            pcode.decode(b"", layout)

    def test_standalone_xlm_workbook(self):
        raw = b'ID;PWXL;N;E\nO;L;E;D;V0;K47;G100 0.001\nNN;NAuto_Open;ER1C1\nC;Y1;X1;KTRUE;EHALT()\nE\n'
        result = xlm.analyze(raw, name="example.slk", strict_semantics=True)
        self.assertTrue(result["records"])
        self.assertTrue(result["workbook"]["macrosheets"])

    def test_isolated_languages(self):
        source = 'Sub AutoOpen()\nDim answer As Integer\nanswer = 42\nEnd Sub'
        tree = vba.parse_module(source)
        self.assertEqual(tree["diagnostics"], [])
        self.assertTrue(tree["items"])
        self.assertEqual(vba.scan(source)[0]["kind"], "auto_entrypoint")
        result = vba.emulate({"Example": source})
        self.assertIn("AutoOpen", result["flow"]["entrypoints"])
        self.assertTrue(result["records"])
        self.assertEqual(xlm.parse_formula("=1+2")["kind"]["Binary"]["op"], "+")
