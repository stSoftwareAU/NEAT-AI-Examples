#!/bin/bash
set -euo pipefail

# Runs one test by --filter and fails when the filter runs no test (Issue #948).
#
# `deno test --filter` exits 0 when nothing matches, so a renamed or ignored
# test silently stops running. This wrapper counts the testcases that really
# ran in deno's JUnit report: lines with <testcase minus lines with <skipped/>.
# Deno lists filtered-out and ignored tests as <skipped/> testcases, and names
# are XML-escaped, so test output cannot fake a tag or a summary line.
#
# Usage: quality/run_filtered_test.sh TEST_FILE FILTER [DENO_TEST_FLAG...]

if [ "$#" -lt 2 ] || [ -z "$1" ] || [ -z "$2" ]; then
  echo "Usage: quality/run_filtered_test.sh TEST_FILE FILTER [DENO_TEST_FLAG...]" >&2
  exit 2
fi

test_file="$1"
filter="$2"
shift 2

report_dir="$(mktemp -d)"
trap 'rm -rf "${report_dir}"' EXIT
report="${report_dir}/junit.xml"

status=0
deno test "$@" "${test_file}" --filter "${filter}" --junit-path="${report}" || status=$?
if [ "${status}" -ne 0 ]; then
  exit "${status}"
fi

if [ ! -s "${report}" ]; then
  echo "run_filtered_test: deno wrote no JUnit report for ${test_file}" >&2
  exit 1
fi

ran="$(awk '/<testcase /{ran++} /<skipped\/>/{skipped++} END{print ran-skipped+0}' "${report}")"
if [ "${ran}" -eq 0 ]; then
  echo "run_filtered_test: filter \"${filter}\" ran no test in ${test_file} — was the test renamed or ignored?" >&2
  exit 1
fi
