#!/bin/sh
# Stand-in for `task`: logs each step it is asked for to $FAKE_TASK_DIR/calls
# and the COS_GATES it saw to $FAKE_TASK_DIR/cos_gates; fails a step when
# $FAKE_TASK_DIR/fail-<step> exists; when hang-<step> exists, starts a
# grandchild that records its pid in grandchild.pid, then hangs.
echo "$1" >> "$FAKE_TASK_DIR/calls"
echo "${COS_GATES:-unset}" > "$FAKE_TASK_DIR/cos_gates"
if [ -e "$FAKE_TASK_DIR/hang-$1" ]; then
  sleep 60 &
  echo $! > "$FAKE_TASK_DIR/grandchild.pid"
  sleep 60
fi
test ! -e "$FAKE_TASK_DIR/fail-$1"
