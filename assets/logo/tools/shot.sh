#!/bin/bash
# shot.sh in.svg out.png W H [bg]
bg=${5:-#060b17}
cat > /tmp/logo/_w.html <<H
<html><body style="margin:0;background:$bg"><img src="file://$1" style="width:$3px;height:$4px;display:block"></body></html>
H
google-chrome --headless=new --no-sandbox --disable-gpu --hide-scrollbars --screenshot="$2" --window-size=$3,$4 file:///tmp/logo/_w.html >/dev/null 2>&1
