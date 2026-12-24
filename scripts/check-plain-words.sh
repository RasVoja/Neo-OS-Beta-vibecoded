#!/bin/sh
# Plain words in every message (step 1227, first part): the texts a person
# reads in Neo DOS and on the desk carry no programmer's jargon. Fails when
# a quoted text in user/neodos or user/display holds one of the words below;
# say what happened and what to do instead (see docs/PLAIN-WORDS.md).
cd "$(dirname "$0")/.." || exit 1
words='errno|EINVAL|ENOENT|EACCES|segfault|segmentation fault|null pointer|nullptr|stack trace|syscall failed|invalid handle|fatal exception|undefined behaviou?r|core dumped|unhandled exception'
hits=$(grep -rnoiE "\"[^\"]*($words)[^\"]*\"" user/neodos/src user/display/src)
if [ -n "$hits" ]; then
  echo "Programmer's words in a message; write what happened and what to do (docs/PLAIN-WORDS.md):"
  echo "$hits"
  exit 1
fi
echo "Plain words: no programmer's jargon in the messages."
