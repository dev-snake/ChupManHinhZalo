#!/bin/bash
# Nhật ký portal gần đây và quyền chụp đang lưu.
journalctl --user --since "-3min" --no-pager -o cat | grep -iE "portal|screenshot|access|focus|spike" | tail -15
gdbus call --session -d org.freedesktop.impl.portal.PermissionStore -o /org/freedesktop/impl/portal/PermissionStore -m org.freedesktop.impl.portal.PermissionStore.Lookup screenshot screenshot
ls -la ~/Pictures ~/Pictures/Screenshots 2>/dev/null
