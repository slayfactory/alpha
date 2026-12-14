param([string]$scr, [string]$hookSrc)
$ErrorActionPreference = 'Continue'
$d = "$scr\ps"; if (Test-Path $d) { Remove-Item -Recurse -Force $d }; New-Item -ItemType Directory $d | Out-Null
Set-Location $d
$env:GIT_AUTHOR_NAME = 't'; $env:GIT_AUTHOR_EMAIL = 't@t'; $env:GIT_COMMITTER_NAME = 't'; $env:GIT_COMMITTER_EMAIL = 't@t'
git init -q -b master m 2>&1 | Out-Null; Set-Location m
'1' | Set-Content f; git add f 2>$null; git commit -qm c1 2>&1 | Out-Null
git branch feat; git worktree add -q ..\w feat 2>&1 | Out-Null
$hk = (Get-Content $hookSrc -Raw) -replace '@MODE@', 'both' -replace '@RECORDS@', "$scr/land-records.jsonl"
[IO.File]::WriteAllText("$d\m\.git\hooks\reference-transaction", ($hk -replace "`r`n", "`n"))
"--- commit on master from PowerShell"
'2' | Set-Content f; git add f 2>$null; git commit -qm c2 2>&1 | Select-Object -First 2
"exit=$LASTEXITCODE  master=$(git rev-parse --short master)"
"--- plumbing ref update of master from PowerShell"
git update-ref refs/heads/master feat 2>&1 | Select-Object -First 2; "exit=$LASTEXITCODE"
"--- commit in the other worktree (feat) from PowerShell"
Set-Location ..\w; 'x' | Set-Content g; git add g 2>$null; git commit -qm g 2>&1 | Select-Object -First 2; "exit=$LASTEXITCODE  feat=$(git rev-parse --short feat)"
"--- git version / sh used by hooks"
git --version; (Get-Command git).Source
