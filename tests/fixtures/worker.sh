#!/bin/sh
set -eu
if [ "$1" = --version ]; then echo 'opencode v2.5.1'; exit; fi
if [ "$2" = --help ]; then echo '--format json --model provider/model#variant --standalone --session'; exit; fi
test "$1 $2 $3 $4 $5" = 'run --standalone --format json --model'
case "$6" in test/fixture|test/special|test/special#high) ;; *) exit 1 ;; esac
case "$7" in *CHECK_ROUTE*) test "$6" = test/special#high ;; esac
test -z "${NOXLET_TRUSTED_PROJECT:-}${SECRET_TOKEN:-}${ANTHROPIC_API_KEY:-}${NOXLET_CLAUDE_API_KEY:-}"
case "$7" in *REQUIRE_INPUT*) case "$7" in *'"result":"checked"'*) ;; *) exit 1 ;; esac ;; esac
payload='{"status":"completed","evidence":"checked"}'
session=${9:-ses_$$}
case "$7" in *CAPTURE_HANG*) printf '%s' "$NOXLET_CALLER" > pending-context; mv pending-context attempt-context ;; esac
if [ "${7#*CHECK_ARTIFACT}" != "$7" ]; then
  case "$7" in
    *'"error":"worker_exit"'*) test -f artifact ;;
    *) payload='{"status":"delegate","to":"editor","title":"WRITE_ARTIFACT"}' ;;
  esac
elif [ "${7#*WRITE_ARTIFACT}" != "$7" ]; then
  if [ ! -f artifact ]; then touch artifact; exit 1; fi
elif [ "${7#*PASS_TO_SAM}" != "$7" ]; then
  case "$7" in *'"children"'*) ;; *) payload='{"status":"delegate","to":"sam","title":"CONSULT_KIM"}' ;; esac
elif [ "${7#*RECORD_CHOICE}" != "$7" ]; then
  payload='{"status":"completed","evidence":"Confirmed","decisions":[{"title":"A","reason":"Simple"},{"title":"A","reason":"Simple"}]}'
elif [ "${7#*FAIL_RESUME}" != "$7" ]; then
  test -z "${9:-}"
  case "$7" in *'original content'*) ;; *) exit 1 ;; esac
elif [ "${7#*MEMBER_POST}" != "$7" ]; then
  if "$NOXLET_BIN" send --thread th1 --to kim forbidden; then exit 1; fi
  if "$NOXLET_BIN" send --to sam forbidden; then exit 1; fi
  "$NOXLET_BIN" send --to kim hello | grep -q '"sender":"sam"'
  "$NOXLET_BIN" decision add Selected --reason Simpler | grep -q '"author":"sam"'
elif [ "${7#*WAIT_FOR_MEMBER}" != "$7" ]; then
  case "$7" in *'"state":"interrupted"'*) payload='{"status":"completed","evidence":"Interruption observed"}' ;; *) payload='{"status":"ask","to":"kim","text":"HANG"}' ;; esac
elif [ "${7#*CONSULT_KIM}" != "$7" ]; then
  case "$7" in
    'Member: kim.'*) payload='{"status":"completed","evidence":"Kim approves"}' ;;
    *'Kim approves'*)
      case "$7" in *'Kim approves'*'Kim approves'*) exit 1 ;; esac
      case "$7" in *'"consultation":'*'"result":"Kim approves"'*'"reply_to":"m1"'*) ;; *) exit 1 ;; esac
      payload='{"status":"completed","evidence":"Consulted","decisions":[{"title":"Choose A","reason":"Fewer steps"}]}' ;;
    *) payload='{"status":"ask","to":"kim","text":"CONSULT_KIM: Can we use A?"}' ;;
  esac
elif [ "${7#*FIRST_THREAD}" != "$7" ] || [ "${7#*FROM_DISCUSSION}" != "$7" ]; then
  case "$7" in *'private fact'*) ;; *) exit 1 ;; esac
  case "$7" in *'Hello there'*) exit 1 ;; esac
  case "$7" in *'"instruction":"NEXT_THREAD"'*) test "${9:-}" = ses_thread ;; *'"instruction":"FIRST_THREAD"'*) test -z "${9:-}"; session=ses_thread ;; esac
elif [ "${7#*INTERNAL_CLI}" != "$7" ]; then
  printf '%s' "$NOXLET_CALLER" > attempt-context
  "$NOXLET_BIN" --json team | grep -q 'editor'
  if "$NOXLET_BIN" --json stop; then exit 1; fi
  if "$NOXLET_BIN" --json decision answer d1 forged; then exit 1; fi
  if "$NOXLET_BIN" --json task --to observer forbidden; then exit 1; fi
  "$NOXLET_BIN" --json task --to editor 'child review' | grep -q '"parent":"t1"'
  if "$NOXLET_BIN" --json task --to editor excessive; then exit 1; fi
elif [ "${7#*CYCLE_ROOT}" != "$7" ] || [ "${7#*CYCLE_CHILD}" != "$7" ]; then
  case "$7" in
    *'"error":"delegation_cycle"'*) payload='{"status":"completed","evidence":"Child failure reported"}' ;;
    'Member: editor.'*) payload='{"status":"delegate","to":"author","title":"Back to author"}' ;;
    *) payload='{"status":"delegate","to":"editor","title":"CYCLE_CHILD"}' ;;
  esac
elif [ "${7#*DENIED_TARGET}" != "$7" ]; then
  payload='{"status":"delegate","to":"observer","title":"invalid"}'
elif [ "${7#*WAIT_REVIEW}" != "$7" ] || [ "${7#*BAD_EXIT_DELEGATE}" != "$7" ]; then
  case "$7" in
    *'"result":"checked"'*) payload='{"status":"completed","evidence":"Review incorporated"}' ;;
    *'"error":"run_limit"'*|*'"error":"policy_denied"'*) payload='{"status":"completed","evidence":"Child failure reported"}' ;;
    *) payload='{"status":"delegate","to":"editor","title":"ASK for scope"}' ;;
  esac
elif [ "${7#*LAZY_CATALOG}" != "$7" ]; then
  case "$7" in *BODY_*|*SIDE_FILE*|*research*) exit 1 ;; *'.agents/skills/review/SKILL.md'*) ;; *) exit 1 ;; esac
  grep -q 'SIDE_FILE' .agents/skills/review/references/rules.md
elif [ "${7#*EXPLICIT_SKILL}" != "$7" ]; then
  grep -q 'deny' opencode.json
  case "$7" in *BODY_review*BODY_review*|*BODY_research*|*SIDE_FILE*) exit 1 ;; *BODY_review*) ;; *) exit 1 ;; esac
elif [ "${7#*REMEMBER}" != "$7" ]; then
  test -z "${8:-}"; session=ses_stable
elif [ "${7#*RECALL}" != "$7" ]; then
  test "${8:-} ${9:-}" = '--session ses_stable'; session=ses_stable
elif [ "${7#*SESSION_MISMATCH}" != "$7" ]; then
  test "${8:-} ${9:-}" = '--session ses_stable'; session=ses_unexpected
elif [ "${7#*LOCAL_TOOLS}" != "$7" ]; then
  test -f noxlet.yaml
  session=ses_local
elif [ "${7#*GUIDED}" != "$7" ]; then
  case "$7" in *'First instructions'*) payload='{"status":"completed","evidence":"Original guidance used"}' ;; *) exit 1 ;; esac
else
  printf '%s\n' "$7" >> calls
case "$7" in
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
  *WRONG_TYPE*) payload='{"status":"completed","evidence":37,"private":"fixture-secret"}' ;;
  *NUMBER_RESULT*) payload='{"status":"completed","evidence":37}' ;;
  *UNKNOWN_STATUS*) payload='{"status":"fixture-secret"}' ;;
  *BAD_RECORD*) payload='{"status":"completed","evidence":"fixture-secret","decisions":[{"title":"A","reason":""}]}' ;;
  *BAD_QUESTION*) payload='{"status":"needs_input","question":"","options":["fixture-secret"]}' ;;
  *NOT_JSON*) payload='fixture-secret' ;;
  *METERED*)
    printf '{"type":"step_start","sessionID":"%s","part":{"type":"step-start"}}\n' "$session"
    printf '{"type":"tool_use","sessionID":"%s","part":{"tool":"read","input":"fixture-secret"}}\n' "$session"
    printf '{"type":"step_finish","sessionID":"%s","part":{"type":"step-finish","reason":"tool-calls","tokens":{"input":12,"output":3,"cache":{"read":7,"write":0}},"cost":0}}\n' "$session"
    ;;
esac
fi
printf '{"type":"step_start","sessionID":"%s","part":{"type":"step-start"}}\n' "$session"
case "$7" in *FORBIDDEN*) echo '{"type":"tool_use","sessionID":"ses_test"}' ;; esac
case "$7" in *FORBIDDEN_LONG*) exec sleep 15 ;; esac
escaped=$(printf '%s' "$payload" | sed 's/\\/\\\\/g;s/"/\\"/g')
printf '{"type":"text","sessionID":"%s","part":{"type":"text","text":"%s"}}\n' "$session" "$escaped"
cache=''
case "$7" in
  *METERED_PARTIAL*) cache=',"cache":{"read":-1}' ;;
  *METERED*) cache=',"cache":{"read":11,"write":0}' ;;
esac
printf '{"type":"step_finish","sessionID":"%s","part":{"type":"step-finish","reason":"stop","tokens":{"input":6,"output":2%s},"cost":0.01}}\n' "$session" "$cache"
case "$7" in *BAD_EXIT*) echo 'secret-value' >&2; exit 1 ;; esac
