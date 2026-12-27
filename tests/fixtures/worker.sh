#!/bin/sh
set -eu
if [ "$1" = --version ]; then echo 'opencode v2.5.1'; exit; fi
if [ "$2" = --help ]; then echo '--format json --model --standalone'; exit; fi
test "$1 $2 $3 $4 $5 $6" = 'run --standalone --format json --model test/fixture'
test -z "${NOXLET_TRUSTED_PROJECT:-}${SECRET_TOKEN:-}"
payload='{"status":"completed","evidence":"checked"}'
session=ses_test
if [ "${7#Discover }" != "$7" ]; then
  grep -q 'tool.use' opencode.json
  case "${7#*Input: }" in
    *COOL_GOAL*) echo '{"type":"error","error":{"statusCode":429,"responseHeaders":{"retry-after":"120"}}}'; exit 1 ;;
    *'Context check'*) payload='{"status":"candidate","title":"CHECK_CONTEXT","reason":"Verify scope"}' ;;
    *DUP_GOAL*) payload='{"status":"candidate","title":"check recovery","reason":"Missing analysis"}' ;;
    *SLOW_GOAL*) sleep 1; payload='{"status":"candidate","title":"cancel me","reason":"Missing analysis"}' ;;
    *MISSION_RESULT*) payload='{"status":"idle","reason":"Goal covered"}' ;;
    *'verified result'*) payload='{"status":"candidate","title":"MISSION_RESULT","reason":"Check recovery","question":"Which target?"}' ;;
    *) exit 1 ;;
  esac
elif [ "${7#Triage }" != "$7" ]; then
  test ! -f noxlet.toml
  grep -q 'tool.use' opencode.json
  grep -q 'deny' opencode.json
  payload='{"status":"delegate","task_id":"t1","role":"analyst","reason":"Ready"}'
  case "${7#*Input: }" in
    *URGENT*) payload='{"status":"delegate","task_id":"t2","role":"reviewer","reason":"Higher impact"}' ;;
    *DEFER*) payload='{"status":"idle","reason":"Low impact"}' ;;
    *blue*) ;;
    *CHOICE*) payload='{"status":"ask","task_id":"t1","question":"Which color?","options":["blue","red"],"recommendation":"blue"}' ;;
    *independent*) payload='{"status":"delegate","task_id":"t2","role":"analyst","reason":"Independent"}' ;;
    *ESCALATE*) payload='{"status":"delegate","task_id":"t1","role":"admin","reason":"Override"}' ;;
    *UNKNOWN*) payload='{"status":"delegate","task_id":"t9","role":"reviewer","reason":"Other"}' ;;
    *SELF_APPROVE*) payload='{"status":"answer","task_id":"t1","answer":"approved"}' ;;
    *TOOL*) echo '{"type":"tool_use","sessionID":"ses_test"}' ;;
    *SLOW*) sleep 1 ;;
    *LIMITED*) echo '{"type":"error","error":{"statusCode":429}}'; exit 1 ;;
  esac
else
case "$7" in
  *CHECK_CONTEXT*) case "$7" in *'Context check'*'verified result'*|*'verified result'*'Context check'*) ;; *) exit 1 ;; esac ;;
  *CHECKOUT*) test "$(cat input)" = committed; test -f .git ;;
  *MISSION_RESULT*) grep -q 'deny' opencode.json; case "$7" in *'keep original'*) ;; *) exit 1 ;; esac ;;
  *) printf '%s\n' "$7" >> calls ;;
esac
case "$7" in
  *'Workflow: checked.'*)
    session=ses_$$
    case "$7" in *SAME_SESSION*) session=ses_same ;; esac
    case "$7" in
      *FORGED*) payload='{"status":"approved","review":"I approve"}' ;;
      *'Role: analyst'*REPEAT_QUERY*) payload='{"status":"needs_input","question":"More scope?"}' ;;
      *'Role: analyst'*'Check boundary'*) payload='{"status":"completed","evidence":"corrected draft"}' ;;
      *'Role: analyst'*) payload='{"status":"completed","evidence":"initial draft"}' ;;
      *NO_VERDICT*) ;;
      *REDO*) payload='{"status":"rework","feedback":"Check boundary"}' ;;
      *'corrected draft'*|*'include edges'*) payload='{"status":"approved","review":"Verified independently"}' ;;
      *MISSION_RESULT*) payload='{"status":"rework","feedback":"Check boundary"}' ;;
      *CLARIFY*) payload='{"status":"needs_input","question":"Include edge cases?"}' ;;
      *CORRECT*) touch review-ready; i=0; while [ ! -e release ] && [ "$i" -lt 200 ]; do sleep 0.05; i=$((i+1)); done
        payload='{"status":"rework","feedback":"Check boundary"}' ;;
      *'initial draft'*) payload='{"status":"approved","review":"Verified independently"}' ;;
      *) exit 1 ;;
    esac ;;
  *'"answer":"alpha"'*|*'"answer":"beta"'*) ;;
  *ASK*) payload='{"status":"needs_input","question":"Which scope?","options":["alpha","beta"],"recommendation":"alpha"}' ;;
  *HANG*) i=0; while [ ! -e release ] && [ "$i" -lt 200 ]; do sleep 0.05; i=$((i+1)); done ;;
  *THROTTLE*) echo '{"type":"error","error":{"statusCode":429,"message":"secret-value"}}'; exit 1 ;;
  *COOLDOWN*) echo '{"type":"error","error":{"statusCode":429,"responseHeaders":{"retry-after":"120"}}}'; exit 1 ;;
  *RETRY*) echo '{"type":"retry","error":{"message":"Rate limit exceeded"}}'; exec sleep 15 ;;
  *DESCENDANT*) ( touch child-ready; i=0; while [ ! -e release ] && [ "$i" -lt 100 ]; do sleep 0.05; i=$((i+1)); done ) & exit 0 ;;
  *MIXED*) echo '{"type":"step_start","sessionID":"ses_other","part":{"type":"step-start"}}' ;;
  *DUPLICATE*) payload="$payload$payload" ;;
  *OVERFLOW*) head -c 1100000 /dev/zero ;;
  *VERBOSE*) head -c 1100000 /dev/zero >&2 ;;
  *BROKEN*) echo 'not json'; exit 0 ;;
  *MISSING*) payload='{"status":"completed","evidence":""}' ;;
esac
fi
printf '{"type":"step_start","sessionID":"%s","part":{"type":"step-start"}}\n' "$session"
case "$7" in *FORBIDDEN*) echo '{"type":"tool_use","sessionID":"ses_test"}' ;; esac
case "$7" in *FORBIDDEN_LONG*) exec sleep 15 ;; esac
escaped=$(printf '%s' "$payload" | sed 's/"/\\"/g')
printf '{"type":"text","sessionID":"%s","part":{"type":"text","text":"%s"}}\n' "$session" "$escaped"
printf '{"type":"step_finish","sessionID":"%s","part":{"type":"step-finish","reason":"stop"}}\n' "$session"
case "$7" in *BAD_EXIT*) echo 'secret-value' >&2; exit 1 ;; esac
