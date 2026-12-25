#!/usr/bin/env bash

offsite_upload() {
  local dir
  for dir in "$root"/????-??-??; do
    [[ -s $dir/.run ]] || continue
    rclone copy "$dir" "$remote/daily/$(<"$dir/.run")" --include '/*.dump.age' --include '/SHA256SUMS' || return 1
  done
  offsite_objects
}

offsite_objects() {
  [[ -z ${BACKUP_S3_SOURCE:-} ]] ||
    rclone sync "$BACKUP_S3_SOURCE" "$remote/objects" --backup-dir "$remote/objects-versions/$run"
}

offsite_monthly() {
  local dest="$remote/monthly/$run" complete status=0
  complete=$(rclone lsf -R --files-only --include "/${day%-*}-*/SHA256SUMS" "$remote/monthly" 2>/dev/null) || status=$?
  ((status == 0 || status == 3)) || return 1
  [[ -z $complete ]] || return 0
  rclone copy "$target" "$dest" --include '/*.dump.age' &&
    rclone copy "$target/SHA256SUMS" "$dest"
}

offsite_prune_folder() {
  local parent="$remote/$1" oldest="$2" names name
  names=$(rclone lsf --dirs-only "$parent") || return 1
  while read -r name; do
    name=${name%/}
    if [[ $name =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{6}$ && $name < $oldest ]]; then
      rclone purge "$parent/$name" || return 1
    fi
  done <<<"$names"
}

offsite_prune() {
  local oldest_day oldest_month
  oldest_day=$(date -d "$day - 29 days" +%F)
  oldest_month=$(date -d "${day%-*}-01 - 11 months" +%Y-%m)
  offsite_prune_folder daily "$oldest_day" &&
    offsite_prune_folder monthly "$oldest_month" &&
    { [[ -z ${BACKUP_S3_SOURCE:-} ]] || ! rclone lsf "$remote/objects-versions" >/dev/null 2>&1 ||
      offsite_prune_folder objects-versions "$oldest_day"; }
}

offsite_bytes() {
  rclone size --json "$remote" | sed -n 's/.*"bytes": *\([0-9]*\).*/\1/p'
}
