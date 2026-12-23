#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
python3 -m unittest discover -s infra/move/tests
bash infra/move/tests/move_test.sh
bash infra/move/tests/rehearse_test.sh
