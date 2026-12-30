#!/bin/sh
# Opens Crawlroad in the browser: the same as `crawlroad ui` in a terminal.
# If this opens a window, closing it closes Crawlroad.
"$(dirname "$0")/crawlroad" ui "$@" && exit

# With a window of its own, it would close before anybody could read why.
if [ -t 0 ]; then
  printf 'Press Enter to close. '
  read -r _
fi
exit 1
