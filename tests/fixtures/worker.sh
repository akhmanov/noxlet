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
    *'"workflow":"development"'*) payload='{"status":"delegate","task_id":"t1","role":"developer","reason":"Build it"}' ;;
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
elif [ "${7#Role: developer}" != "$7" ]; then
  test -f .git
  case "$7" in *GUARDED*)
    case "${OPENCODE_CONFIG_CONTENT:-}" in *'shell:*'*'external_directory:*'*'subagent:*'*) ;; *) exit 1 ;; esac ;;
  esac
  session=ses_$$
  case "$7" in *REUSED*) session=ses_shared ;; esac
  case "$7" in
    *EMPTY*) ;;
    *)
      printf 'from slot import first_free\nassert first_free(540,600,30,[(540,547)]) == 547\nassert first_free(0,20,21,[]) is None\n' > test_slot.py
      case "$7" in
        *'Add boundary test'*) echo '# reviewed' >> slot.py; echo 'assert first_free(0,60,30,[(30,60)]) == 0' >> test_slot.py ;;
        *'test_slot.py exited 1'*) printf 'def first_free(start,end,duration,busy):\n    for a,b in sorted(busy):\n        if start+duration <= min(a,end): return start\n        start=max(start,b)\n    return start if start+duration <= end else None\n' > slot.py ;;
        *FAIL_ALWAYS*|*SLOTCHECK*) printf 'def first_free(*args): return 0\n' > slot.py ;;
        *) printf 'def first_free(start,end,duration,busy):\n    return next((t for t in range(start,end-duration+1) if all(t+duration<=a or t>=b for a,b in busy)),None)\n' > slot.py ;;
      esac
      case "$7" in *BINARY*) printf '\000\001' > binary.dat ;; *OVERSIZE*) head -c 52000 /dev/zero | tr '\000' x > big.txt ;; esac
      case "$7" in *FAIL_ALWAYS*) echo 'raise AssertionError' >> test_slot.py ;; esac ;;
  esac
elif [ "${7#Role: engineering reviewer}" != "$7" ]; then
  grep -q 'deny' opencode.json
  test ! -f .git
  session=ses_$$
  case "$7" in *REUSED*) session=ses_shared ;; *SLOW_REVIEW*) sleep 1 ;; esac
  case "$7" in *'+def first_free'*'test_slot.py'*) ;; *) exit 1 ;; esac
  payload='{"status":"approved","review":"Verified diff"}'
  case "$7" in *'# reviewed'*) ;; *SLOTCHECK*) payload='{"status":"rework","feedback":"Add boundary test"}' ;; esac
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
