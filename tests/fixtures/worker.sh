#!/bin/sh
set -eu
if [ "$1" = --version ]; then echo 'opencode v2.5.1'; exit; fi
if [ "$2" = --help ]; then echo '--format json --model provider/model#variant --standalone --session'; exit; fi
test "$1 $2 $3 $4 $5" = 'run --standalone --format json --model'
case "$6" in test/fixture|test/special|test/special#high) ;; *) exit 1 ;; esac
case "$7" in *CHECK_ROUTE*) test "$6" = test/special#high ;; esac
test -z "${NOXLET_TRUSTED_PROJECT:-}${SECRET_TOKEN:-}${ANTHROPIC_API_KEY:-}${NOXLET_CLAUDE_API_KEY:-}"
case "$7" in *REQUIRE_INPUT*) case "$7" in *'"result":"checked"'*) ;; *) exit 1 ;; esac ;; esac
payload=checked
request() {
  if receipt=$("$NOXLET_BIN" --json "$@" 2>&1); then return 0; fi
  code=$(printf '%s' "$receipt" | sed -n 's/.*"code":"\([a-z_]*\)".*/\1/p')
  test -n "$code"
  "$NOXLET_BIN" fail "$code" >/dev/null
  return 1
}
handoff() {
  if request "$@"; then
    id=$(printf '%s' "$receipt" | sed -n 's/.*"id":"\([tm][0-9]*\)".*/\1/p')
    "$NOXLET_BIN" yield --after "$id" >/dev/null
  fi
}
session=${9:-ses_$$}
case "$7" in
  *'"instruction":"RECOVERY_SERIES"'*)
    case "$7" in
      *'"children"'*)
        if "$NOXLET_BIN" task replace t3 --generation 1 --key foreign inspect; then exit 1; fi
        request cycle next --key follow --summary 'Checks accepted' FOLLOW_UP ;;
      *) handoff task --reserve --to lead RECOVERY_PAIR ;;
    esac ;;
  *'"instruction":"RECOVERY_PAIR"'*)
    case "$7" in
      *'"id":"t5"'*)
        "$NOXLET_BIN" task show t5 | grep -q '"evidence":"checked"'
        request task accept t3 --generation 1 --replacement t5 --key verified --reason 'Test and review on frozen v1' ;;
      *'"children"'*)
        "$NOXLET_BIN" task show t4 | grep -q '"evidence":"checked"'
        handoff task replace t3 --generation 1 --key independent 'Review frozen v1' ;;
      *)
        request task --reserve --to check REVIEW_PROVIDER_ERROR
        request task --reserve --to tester 'Test frozen v1'
        request yield --after t3,t4 ;;
    esac ;;
  *'"instruction":"REVIEW_PROVIDER_ERROR"'*) echo '{"type":"error","error":{"message":"fixture failure"}}'; exit 1 ;;
  *'"instruction":"RECOVERY_PARTIAL"'*)
    case "$7" in *'"children"'*) payload='Escalated' ;; *) handoff task --reserve --to check PARTIAL_STREAM ;; esac ;;
  *'"instruction":"PARTIAL_STREAM"'*)
    echo '{"type":"step_start","sessionID":"ses_partial","part":{"type":"step-start"}}'
    echo '{"type":"error","error":{"statusCode":503}}'; exit 1 ;;
  *'"instruction":"RECOVERY_UNKNOWN"'*) handoff task --reserve --to check UNCERTAIN_WORK ;;
  *'"instruction":"RECOVERY_CRASH"'*) handoff task --reserve --to check UNCERTAIN_CRASH ;;
  *'"instruction":"UNCERTAIN_CRASH"'*) request fail --kind uncertain 'Cannot establish effects'; exit 1 ;;
  *'"instruction":"UNCERTAIN_WORK"'*) request fail --kind uncertain 'Cannot establish effects' ;;
  *'"instruction":"RECOVERY_TWICE"'*)
    case "$7" in
      *'"id":"t3"'*)
        if "$NOXLET_BIN" task replace t3 --generation 1 --key loop inspect; then exit 1; fi
        if "$NOXLET_BIN" task accept t2 --generation 1 --replacement t3 --key wrong --reason rejected; then exit 1; fi
        payload='Escalated' ;;
      *'"children"'*) handoff task replace t2 --generation 1 --key repair TEMPORARY_ALWAYS ;;
      *) handoff task --reserve --to check TEMPORARY_ALWAYS ;;
    esac ;;
  *'"instruction":"RECOVERY_ALWAYS"'*|*'"instruction":"RECOVERY_WRITE"'*|*'"instruction":"RECOVERY_BUG"'*)
    case "$7" in
      *'"children"'*) payload='Escalated' ;;
      *RECOVERY_ALWAYS*) handoff task --reserve --to check TEMPORARY_ALWAYS ;;
      *RECOVERY_WRITE*) handoff task --reserve --to check WRITE_ARTIFACT ;;
      *RECOVERY_BUG*) handoff task --reserve --to check IMPLEMENTATION_BUG ;;
    esac ;;
  *'"instruction":"TEMPORARY_ALWAYS"'*) echo '{"type":"error","error":{"statusCode":503}}'; exit 1 ;;
  *'"instruction":"IMPLEMENTATION_BUG"'*) request fail --kind implementation 'Regression in candidate' ;;
  *'"instruction":"RECOVERY_ONCE"'*)
    case "$7" in
      *'"children"'*) payload='checked after retry' ;;
      *) handoff task --reserve --to check TEMPORARY_ONCE ;;
    esac ;;
  *'"instruction":"TEMPORARY_ONCE"'*)
    if [ ! -e transient-seen ]; then
      touch transient-seen
      echo '{"type":"error","error":{"statusCode":503}}'
      exit 1
    fi ;;
  *'"instruction":"RECOVERY_REVIEW"'*)
    case "$7" in
      *'"id":"t3"'*)
        "$NOXLET_BIN" task show t3 | grep -q '"evidence":"checked"'
        "$NOXLET_BIN" task accept t2 --generation 1 --key accepted --replacement t3 --reason 'Verified same revision' >/dev/null
        payload='review verified' ;;
      *'"children"'*)
        "$NOXLET_BIN" task replace t2 --generation 1 --key retry 'inspect again' | grep -q '"id":"t3"'
        "$NOXLET_BIN" task replace t2 --generation 1 --key retry 'inspect again' | grep -q '"id":"t3"'
        "$NOXLET_BIN" yield --after t3 >/dev/null ;;
      *) handoff task --reserve --to check BAD_EXIT ;;
    esac ;;
esac
case "$7" in
  *'"instruction":"LATE_WRITE"'*)
    (sleep 2; echo late >> draft) </dev/null >/dev/null 2>&1 &
    echo "$!" > child-ready; exec sleep 10 ;;
  *'"instruction":"SLOW_ACK"'*) sleep 1.4; echo late >> draft ;;
  *'"instruction":"INSPECT_CONTINUE"'*)
    case "$7" in
      *'"children"'*) request cycle next --key follow --summary 'Inspect before continuing' follow ;;
      *) handoff task --reserve --to check DRAFT_TIMEOUT ;;
    esac ;;
  *'"instruction":"DRAFT_TIMEOUT"'*) echo draft >> draft; exec sleep 10 ;;
  *'"instruction":"WORKSPACE_PAIR"'*)
    case "$7" in
      *'"children"'*) request decision add Checked --reason 'All receipts'; request cycle next --key follow --summary 'Checks received' follow ;;
      *) request task --reserve --to kim check; request task --reserve --to quiet text; request ask --no-wait --to kim advice; request yield --after t2,t3,m1 ;;
    esac ;;
  *'"instruction":"CYCLE_PLAN"'*)
    request cycle defer --key later --summary 'first outcome' --after-minutes 5 CYCLE_REVIEW ;;
  *'"instruction":"CYCLE_REVIEW"'*)
    case "$7" in *'"previous_summary":"first outcome"'*) ;; *) exit 1 ;; esac
    request cycle next --key final --summary 'reviewed' CYCLE_LAST
    request cycle next --key final --summary 'reviewed' CYCLE_LAST ;;
  *'"instruction":"CYCLE_LAST"'*)
    request cycle finish --key finish --summary 'verified second outcome' done ;;
esac
case "$7" in *CAPTURE_HANG*) printf '%s' "$NOXLET_CALLER" > pending-context; mv pending-context attempt-context ;; esac
if [ "${7#*RECOVER_SUMMARY}" != "$7" ]; then
  case "$7" in
    *'Synthesis only:'*)
      case "$7" in *'"result":"checked"'*'"id":"r2"'*) ;; *) exit 1 ;; esac
      if "$NOXLET_BIN" task --to editor repeat; then exit 1; fi
      if "$NOXLET_BIN" complete ' '; then exit 1; fi
      awk 'BEGIN{for(i=0;i<6000;i++) printf "Я"}' | "$NOXLET_BIN" complete --stdin >/dev/null ;;
    *'"children"'*)
      "$NOXLET_BIN" task --key draft --to editor draft | grep -q '"id":"t2"'
      "$NOXLET_BIN" decision add A --reason first --key choice | grep -q '"id":"r1"'
      "$NOXLET_BIN" decision add B --reason revised --supersedes r1 --alternative A >/dev/null
      payload='' ;;
    *)
      "$NOXLET_BIN" decision add A --reason first --key choice >/dev/null
      handoff task --key draft --to editor draft ;;
  esac
elif [ "${7#*CHECK_ARTIFACT}" != "$7" ]; then
  case "$7" in
    *'"error":"worker_exit"'*) test -f artifact ;;
    *) handoff task --reserve --to editor WRITE_ARTIFACT ;;
  esac
elif [ "${7#*WRITE_ARTIFACT}" != "$7" ]; then
  if [ ! -f artifact ]; then touch artifact; exit 1; fi
elif [ "${7#*PASS_TO_SAM}" != "$7" ]; then
  case "$7" in *'"children"'*) ;; *) handoff task --reserve --to sam CONSULT_KIM ;; esac
elif [ "${7#*RECORD_CHOICE}" != "$7" ]; then
  "$NOXLET_BIN" decision add A --reason Simple >/dev/null
  "$NOXLET_BIN" decision add A --reason Simple >/dev/null
  payload=Confirmed
elif [ "${7#*FAIL_RESUME}" != "$7" ]; then
  test -z "${9:-}"
  case "$7" in *'original content'*) ;; *) exit 1 ;; esac
elif [ "${7#*MEMBER_POST}" != "$7" ]; then
  if "$NOXLET_BIN" send --thread th1 --to kim forbidden; then exit 1; fi
  if "$NOXLET_BIN" send --to sam forbidden; then exit 1; fi
  "$NOXLET_BIN" send --to kim hello | grep -q '"sender":"sam"'
  "$NOXLET_BIN" decision add Selected --reason Simpler | grep -q '"author":"sam"'
elif [ "${7#*WAIT_FOR_MEMBER}" != "$7" ]; then
  case "$7" in *'"state":"interrupted"'*) payload='Interruption observed' ;; *) handoff ask --to kim HANG ;; esac
elif [ "${7#*CONSULT_KIM}" != "$7" ]; then
  case "$7" in
    'Member: kim.'*) payload='Kim approves' ;;
    *'Kim approves'*)
      case "$7" in *'Kim approves'*'Kim approves'*) exit 1 ;; esac
      case "$7" in *'"consultation":'*'"result":"Kim approves"'*'"reply_to":"m1"'*) ;; *) exit 1 ;; esac
      "$NOXLET_BIN" decision add 'Choose A' --reason 'Fewer steps' >/dev/null
      payload=Consulted ;;
    *) handoff ask --to kim 'CONSULT_KIM: Can we use A?' ;;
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
    *'"result":"delegation_cycle"'*) payload='Child failure reported' ;;
    'Member: editor.'*) handoff task --reserve --to author 'Back to author' ;;
    *) handoff task --reserve --to editor CYCLE_CHILD ;;
  esac
elif [ "${7#*DENIED_TARGET}" != "$7" ]; then
  handoff task --reserve --to observer invalid
elif [ "${7#*WAIT_REVIEW}" != "$7" ] || [ "${7#*BAD_EXIT_DELEGATE}" != "$7" ]; then
  case "$7" in
    *BAD_EXIT_DELEGATE*) "$NOXLET_BIN" complete provisional >/dev/null; exit 1 ;;
    *'"result":"checked"'*) payload='Review incorporated' ;;
    *'"result":"run_limit"'*|*'"error":"policy_denied"'*) payload='Child failure reported' ;;
    *) handoff task --reserve --to editor 'ASK for scope' ;;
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
  case "$7" in *'First instructions'*) payload='Original guidance used' ;; *) exit 1 ;; esac
else
  printf '%s\n' "$7" >> calls
case "$7" in
  *'"answer":"alpha"'*|*'"answer":"beta"'*) ;;
  *ASK*) request decision request 'Which scope?' --option alpha --option beta --recommendation alpha || : ;;
  *CAPTURE_HANG*) i=0; while [ ! -e release-parent ] && [ ! -e release ] && [ "$i" -lt 200 ]; do sleep 0.05; i=$((i+1)); done ;;
  *HANG*) i=0; while [ ! -e release ] && [ "$i" -lt 200 ]; do sleep 0.05; i=$((i+1)); done ;;
  *THROTTLE*) echo '{"type":"error","error":{"statusCode":429,"message":"secret-value"}}'; exit 1 ;;
  *COOLDOWN*) echo '{"type":"error","error":{"statusCode":429,"responseHeaders":{"retry-after":"120"}}}'; exit 1 ;;
  *RETRY*) echo '{"type":"retry","error":{"message":"Rate limit exceeded"}}'; exec sleep 15 ;;
  *DESCENDANT*) ( touch child-ready; i=0; while [ ! -e release ] && [ "$i" -lt 100 ]; do sleep 0.05; i=$((i+1)); done ) & exit 0 ;;
  *DUPLICATE*) printf '{"type":"step_finish","sessionID":"%s","part":{"type":"step-finish","reason":"stop"}}\n' "$session" ;;
  *MIXED*) echo '{"type":"step_start","sessionID":"ses_other","part":{"type":"step-start"}}' ;;
  *OVERFLOW*) head -c 1100000 /dev/zero ;;
  *VERBOSE*) head -c 1100000 /dev/zero >&2 ;;
  *BROKEN*) echo 'not json'; exit 0 ;;
  *MISSING*) payload='' ;;
  *LITERAL_JSON*) payload='{"status":"delegate","to":"editor","title":"example"}' ;;
  *NOT_JSON*) payload='Plain text' ;;
  *METERED*)
    printf '{"type":"step_start","timestamp":100,"sessionID":"%s","part":{"type":"step-start"}}\n' "$session"
    printf '{"type":"tool_use","sessionID":"%s","part":{"tool":"read","state":{"input":"fixture-secret","output":"fixture-secret Я","time":{"start":110,"end":123},"status":"completed"}}}\n' "$session"
    case "$7" in *MULTITOOL*) printf '{"type":"tool_use","sessionID":"%s","part":{"tool":"fixture-secret","state":{"status":"error","time":{"start":120,"end":115}}}}\n' "$session" ;; esac
    printf '{"type":"step_finish","timestamp":129,"sessionID":"%s","part":{"type":"step-finish","reason":"tool-calls","tokens":{"input":12,"output":3,"cache":{"read":7,"write":0}},"cost":0}}\n' "$session"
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
