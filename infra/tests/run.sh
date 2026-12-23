#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
git ls-files -z --cached --others --exclude-standard 'infra/scripts/*.sh' 'infra/host/*.sh' 'infra/tests/*.sh' | xargs -0 shellcheck
python3 -m unittest discover -s infra/tests
bun test ./infra
for test in infra/tests/*_test.sh; do
  if [[ "$test" == */images_test.sh ]]; then
    continue
  fi
  echo "==> $test"
  bash "$test"
done
