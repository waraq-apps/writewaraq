#!/usr/bin/env bash
# Reads changed paths on stdin and prints `shots=`: the picture-name beginnings the changes call for, comma-separated,
# `all` when a change has no narrower area (a path the table does not name under the source folders), or `none` when
# nothing that is drawn changed. The table ($1) holds `path-beginning<TAB>pictures` rows; the first matching row wins.
set -euo pipefail
table=$1

declare -a prefixes=() pictures=()
while IFS=$'\t' read -r path shots; do
  [[ -z "$path" || "$path" == \#* ]] && continue
  prefixes+=("$path")
  pictures+=("$shots")
done < "$table"

all=false
declare -A chosen=()
while IFS= read -r changed; do
  [ -z "$changed" ] && continue
  matched=""
  for i in "${!prefixes[@]}"; do
    if [[ "$changed" == "${prefixes[$i]}"* ]]; then
      matched=${pictures[$i]}
      break
    fi
  done
  if [ -z "$matched" ]; then
    # Outside the drawn source (notes, tools, licence texts) nothing is pictured; inside it, everything is.
    case "$changed" in
      crates/* | assets/* | Cargo.toml | Cargo.lock | .github/workflows/*) all=true ;;
    esac
    continue
  fi
  [ "$matched" = "all" ] && all=true
  [ "$matched" = "none" ] && continue
  IFS=',' read -ra parts <<< "$matched"
  for part in "${parts[@]}"; do chosen[$part]=1; done
done

if $all; then
  echo "shots=all"
elif [ ${#chosen[@]} -eq 0 ]; then
  echo "shots=none"
else
  echo "shots=$(printf '%s\n' "${!chosen[@]}" | sort | paste -sd, -)"
fi
