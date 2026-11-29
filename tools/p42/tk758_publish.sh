#!/usr/bin/env bash
# TK-758: выкладка кода страницы :8090 — теперь единая tools/p42/publish.sh (TK-764: всё из одного SHA, VERSION); этот файл — обёртка для старых ссылок.
exec bash "$(dirname "${BASH_SOURCE[0]}")/publish.sh" "$@"
