import importlib.util
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

HOST = Path(__file__).resolve().parents[1] / 'host'
sys.path.insert(0, str(HOST))
SPEC = importlib.util.spec_from_file_location('dev_data', HOST / 'dev-data.py')
seed = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(seed)


class SeedTargetTest(unittest.TestCase):
    def test_remote_gateways_are_refused_before_docker_or_http(self):
        for gateway in ('https://example.com', 'http://127.0.0.1:8083@192.0.2.1', 'http://127.0.0.1:8084'):
            with self.subTest(gateway=gateway), patch.object(seed, 'GATEWAY', gateway), patch.object(seed.subprocess, 'run') as docker, patch.object(seed, 'Site') as site:
                with self.assertRaises(SystemExit):
                    seed.main()
                docker.assert_not_called()
                site.assert_not_called()

    def test_alternate_identity_container_is_refused_before_docker(self):
        with patch.object(seed, 'IDENTITY', '241-apps-identity-service-1'), patch.object(seed.subprocess, 'run') as docker, patch.object(seed, 'Site') as site:
            with self.assertRaises(SystemExit):
                seed.main()
            docker.assert_not_called()
            site.assert_not_called()
