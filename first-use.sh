#!/bin/bash
# Plays whole breaks off screen with --strict and fails if any of them made a
# pipeline after ready: a frame frozen the first time something is drawn.
#
#   ./first-use.sh [quality ...]      (medium if none is given)
#
# Each break starts from a saved seat: by the 4th Street gate with nobody in
# view, facing a long wall on the South Campus, and on South 7th Street by the
# stadium. After ready it does what a player can: the chase view and back,
# glances, signals, hazards, lamps, wipers, horn and brakes, the map, the
# search and a place found in it, the pause menu through every car in both
# views and a paint, and R to get back on the road; then the self-driving to
# that place until the break ends, the park prompt, the parking and the fade.
# Each break that made a pipeline late lists it with what it was first made
# for, and one that did not draw every car twice or found no route fails too,
# having shown less.
#
# It runs the release build (cd game && cargo build --release -p pitstop-game,
# or GAME=<path>) on the installed downtown pack, takes about four minutes a
# seat and quality, and needs this Mac's GPU, so it is not part of check.sh.
# Logs go to $OUT (/tmp/first-use by default).
set -u
cd "$(dirname "$0")"
game=${GAME:-game/target/release/pitstop-game}
out=${OUT:-/tmp/first-use}
[ -x "$game" ] || { echo "no game at $game: build it first"; exit 2; }
seats="gate:583.96,27.63,322.91,-2.7188 wall:2566.11,28,1971.34,0.7040 south:1785.7,28,1683.5,-2.6066"
keys="7-9:left,9-11:right,11-12:up,12-13:down,13-14:k,14-15:j,15-16:l,16-17:h,17-18:s"
keys="$keys,2:v,6:v,19:z,20:z,21:c,22:c,23:x,24:x,25:f,26:f,27:t,28:t,30:m,33:esc"
keys="$keys,35:slash,36:a,36.5:n,37:down,38:return"
# Stopped, as only a car at rest changes: every car in the chase view, long
# enough apart that each one loads and is drawn, and a paint; then every car
# from the seat. Held keys count the time driven, which the map stopped for 3 s.
keys="$keys,35.5-36.8:space,40:esc,41:down,42:right,47:right,52:right,57:right,62:down,63:right,65:left,67:esc"
keys="$keys,69:v,71:esc,72:down,73:right,78:right,83:right,88:right,93:esc,95:v,100:p"
# Then back on the road, the menu having stopped the drive for 49 s more.
keys="$keys,44-45.5:r"
show='{"type":"show","mode":"break","break_seconds":200,"grace_seconds":15}'
failed=0
for quality in "${@:-medium}"; do
  for seat in $seats; do
    name=${seat%%:*}-$quality
    IFS=, read -r x y z yaw <<< "${seat#*:}"
    dir=$out/$name
    rm -rf "$dir"
    mkdir -p "$dir"
    # A car that has been driven is not asked where to start.
    printf '{"version":1,"car":"coupe90","pos":[%s,%s,%s],"yaw":%s,"gear":0,"odometer_m":1.0}' \
      "$x" "$y" "$z" "$yaw" > "$dir/save.json"
    # Standard input stays open until the break ends, as the app keeps it.
    PITSTOP_KEYS=$keys PITSTOP_SAVE=$dir/save.json timeout 600 "$game" --strict --car coupe90 \
      --quality "$quality" --shots "$dir" --every 1000 --shot-after 1000 --size 1512x982@2 \
      < <(echo "$show"; sleep 600) > "$dir/game.log" 2>&1
    code=$?
    late=$(grep -c "made after ready" "$dir/game.log")
    cars=$(grep -o "showing [a-z0-9]* in paint 0" "$dir/game.log" | sort | uniq -c | awk '$1 >= 2' | wc -l)
    routes=$(grep -c "route to" "$dir/game.log")
    echo "$name: exit $code, $late pipelines made after ready,$cars cars drawn twice, $routes routes"
    grep -E "made after ready|first made for" "$dir/game.log" | sed 's/^.*WARN [a-z_:]*: /  /'
    [ "$code" = 0 ] && [ "$cars" -ge 4 ] && [ "$routes" -ge 1 ] || failed=1
  done
done
exit $failed
