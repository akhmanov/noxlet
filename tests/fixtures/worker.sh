#!/bin/sh
set -eu
if [ "$1" = --version ]; then echo 'opencode v2.5.1'; exit; fi
if [ "$2" = --help ]; then echo '--format json --model --standalone --session'; exit; fi
test "$1 $2 $3 $4 $5" = 'run --standalone --format json --model'
case "$6" in test/fixture|test/special) ;; *) exit 1 ;; esac
test -z "${NOXLET_TRUSTED_PROJECT:-}${SECRET_TOKEN:-}"
payload='{"status":"completed","evidence":"checked"}'
session=${9:-ses_$$}
if [ "${7#*REMEMBER}" != "$7" ]; then
  test -z "${8:-}"; session=ses_stable
elif [ "${7#*RECALL}" != "$7" ]; then
  test "${8:-} ${9:-}" = '--session ses_stable'; session=ses_stable
elif [ "${7#*SESSION_MISMATCH}" != "$7" ]; then
  test "${8:-} ${9:-}" = '--session ses_stable'; session=ses_unexpected
elif [ "${7#*LOCAL_TOOLS}" != "$7" ]; then
  test -f noxlet.yaml
  session=ses_local
elif [ "${7#*ASSIGN_ME}" != "$7" ]; then
  test "$6" = test/special
  case "$7" in
    'Triage '*bob*) session=ses_leader; payload='{"status":"delegate","task_id":"t1","role":"bob","reason":"Specialist"}' ;;
    'Role: bob.'*'Keep it formal.'*) grep -q deny opencode.json; session=ses_bob; payload='{"status":"completed","evidence":"Assigned to Bob"}' ;;
    *) exit 1 ;;
  esac
elif [ "${7#*TEMP_TEAM}" != "$7" ]; then
  case "$7" in
    'Plan one '*) session=ses_leader; payload='{"status":"plan","tasks":[{"title":"Write intro","role":"author","acceptance":"Intro","depends_on":[]},{"title":"Conclude","temporary":"Summarize clearly","acceptance":"Conclusion","depends_on":[1]}]}' ;;
    'Role: temp-'*'Write for a local audience.'*) test "$6" = test/fixture; session=ses_intro; payload='{"status":"completed","evidence":"Intro ready"}' ;;
    'Role: temp-'*'Summarize clearly'*'Intro ready'*) session=ses_end; payload='{"status":"completed","evidence":"Summary ready"}' ;;
    'Assess the goal'*'Summary ready'*) session=ses_leader; payload='{"status":"assessment","met":true,"summary":"Both ready"}' ;;
    *) exit 1 ;;
  esac
elif [ "${7#*BRIEF_GOAL}" != "$7" ]; then
  test "$6" = test/special
  case "$7" in
    'Plan one '*"Coordinate the publication."*bob*) session=ses_leader; payload='{"status":"plan","tasks":[{"title":"Compose","agent":"bob","acceptance":"One brief","depends_on":[]}]}' ;;
    'Role: bob.'*) test -z "${8:-}"; payload='{"status":"completed","evidence":"A local brief"}' ;;
    'Assess the goal'*'A local brief'*) test "${8:-} ${9:-}" = '--session ses_leader'; session=ses_leader; payload='{"status":"assessment","met":true,"summary":"Brief complete"}' ;;
    *) exit 1 ;;
  esac
elif [ "${7#*HANDOFF}" != "$7" ] || [ "${7#*NEW_WORK}" != "$7" ]; then
  grep -q deny opencode.json
  case "$7" in
    'Role: alice.'*'Keep it short.'*NEW_WORK*) test -z "${8:-}"; session=ses_other; payload='{"status":"completed","evidence":"Separate session"}' ;;
    'Role: alice.'*'Keep it short.'*Readers*) test "${8:-} ${9:-}" = '--session ses_alice'; session=ses_alice; payload='{"status":"completed","evidence":"Brief notes"}' ;;
    'Role: alice.'*'Write for a local audience.'*'Keep it short.'*) test "$6" = test/fixture; session=ses_alice; payload='{"status":"needs_input","question":"Who?"}' ;;
    'Role: bob.'*'Keep it formal.'*'Brief notes'*) test "$6" = test/special; test -z "${8:-}"; session=ses_bob; payload='{"status":"completed","evidence":"Formal brief"}' ;;
    *) exit 1 ;;
  esac
elif [ "${7#Plan one }" != "$7" ]; then
  payload='{"status":"plan","tasks":[{"title":"GATHER","acceptance":"Facts","depends_on":[],"question":"Which region?"},{"title":"CONDENSE","acceptance":"Short brief","depends_on":[1]}]}'
  case "$7" in
    *PARALLEL_*)
      case "$7" in *PARALLEL_sam*) who=sam ;; *) who=kim ;; esac
      payload=$(printf '{"status":"plan","tasks":[{"title":"HANG","agent":"%s","acceptance":"Ready","depends_on":[]}]}' "$who") ;;
    *SLOW_PLAN*) sleep 1 ;;
    *INVALID_PLAN*) payload='{"status":"plan","tasks":[{"title":"cycle","acceptance":"bad","depends_on":[1]}]}' ;;
  esac
elif [ "${7#Assess the goal}" != "$7" ]; then
  case "$7" in *'Completed city brief'*|*PARALLEL_*) payload='{"status":"assessment","met":true,"summary":"Complete"}' ;; *) exit 1 ;; esac
elif [ "${7#Triage }" != "$7" ]; then
  test ! -f noxlet.yaml
  grep -q 'tool.use' opencode.json
  grep -q 'deny' opencode.json
  payload='{"status":"delegate","task_id":"t1","role":"sam","reason":"Ready"}'
  case "${7#*Input: }" in
    *URGENT*) payload='{"status":"delegate","task_id":"t2","role":"kim","reason":"Higher impact"}' ;;
    *DEFER*) payload='{"status":"idle","reason":"Low impact"}' ;;
    *blue*) ;;
    *CHOICE*) payload='{"status":"ask","task_id":"t1","question":"Which color?","options":["blue","red"],"recommendation":"blue"}' ;;
    *independent*) payload='{"status":"delegate","task_id":"t2","role":"sam","reason":"Independent"}' ;;
    *ESCALATE*) payload='{"status":"delegate","task_id":"t1","role":"admin","reason":"Override"}' ;;
    *UNKNOWN*) payload='{"status":"delegate","task_id":"t9","role":"kim","reason":"Other"}' ;;
    *SELF_APPROVE*) payload='{"status":"answer","task_id":"t1","answer":"approved"}' ;;
    *TOOL*) echo '{"type":"tool_use","sessionID":"ses_test"}' ;;
    *SLOW*) sleep 1 ;;
    *LIMITED*) echo '{"type":"error","error":{"statusCode":429}}'; exit 1 ;;
  esac
elif [ "${7#*GUIDED}" != "$7" ]; then
  case "$7" in *'First instructions'*) payload='{"status":"completed","evidence":"Original guidance used"}' ;; *) exit 1 ;; esac
elif [ "${7#*CITY_BRIEF}" != "$7" ]; then
  case "$7" in
    'Role: alice.'*North*GATHER*) payload='{"status":"completed","evidence":"32000"}' ;;
    'Role: bob.'*GATHER*32000*) payload='{"status":"completed","evidence":"Population 32000"}' ;;
    'Role: alice.'*'Population 32000'*) payload='{"status":"completed","evidence":"Draft city brief"}' ;;
    'Role: bob.'*'Draft city brief'*) payload='{"status":"completed","evidence":"Completed city brief"}' ;;
    *) exit 1 ;;
  esac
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
esac
fi
printf '{"type":"step_start","sessionID":"%s","part":{"type":"step-start"}}\n' "$session"
case "$7" in *FORBIDDEN*) echo '{"type":"tool_use","sessionID":"ses_test"}' ;; esac
case "$7" in *FORBIDDEN_LONG*) exec sleep 15 ;; esac
escaped=$(printf '%s' "$payload" | sed 's/\\/\\\\/g;s/"/\\"/g')
printf '{"type":"text","sessionID":"%s","part":{"type":"text","text":"%s"}}\n' "$session" "$escaped"
printf '{"type":"step_finish","sessionID":"%s","part":{"type":"step-finish","reason":"stop","tokens":{"input":6,"output":2},"cost":0.01}}\n' "$session"
case "$7" in *BAD_EXIT*) echo 'secret-value' >&2; exit 1 ;; esac
