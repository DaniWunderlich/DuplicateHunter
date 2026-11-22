"""Negative tests prevent absent or copied Linux evidence being accepted as Windows."""
import importlib.util, pathlib, unittest
spec=importlib.util.spec_from_file_location('evidence',pathlib.Path('/opt/project/scripts/compare-platform-evidence.py'))
module=importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
class EvidenceTests(unittest.TestCase):
    def test_matching_independent_platforms(self):
        self.assertEqual(module.compare({'schema_version':1,'platform':'linux','semantic':{'files':9}}, {'schema_version':1,'platform':'windows','semantic':{'files':9}}), {'files':9})
    def test_linux_twice_is_not_windows_validation(self):
        report={'schema_version':1,'platform':'linux','semantic':{'files':9}}
        with self.assertRaises(ValueError): module.compare(report,report)
    def test_missing_or_divergent_results_fail(self):
        for report in [{}, {'schema_version':2,'platform':'windows','semantic':{'files':9}}, {'schema_version':1,'platform':'windows','semantic':{'files':8}}]:
            with self.assertRaises(ValueError): module.compare({'schema_version':1,'platform':'linux','semantic':{'files':9}},report)
if __name__=='__main__': unittest.main()
