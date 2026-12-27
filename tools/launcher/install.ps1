# Instala o iniciador pessoal no Windows. A compilação ocorre no clone privado.
$ErrorActionPreference = "Stop"
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$dest = Join-Path $env:LOCALAPPDATA "Du Corre"
$source = Join-Path $dest "source"
$icon = Join-Path $root "generated\brand\du-corre.ico"
$compiler = "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe"
$python = (Get-Command python.exe).Source
$paths = @("git.exe","cargo.exe","node.exe") | ForEach-Object {
    Split-Path (Get-Command $_).Source
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
New-Item -ItemType Directory -Force -Path $dest | Out-Null
if (!(Test-Path -LiteralPath $source)) {
    git clone --branch main --single-branch https://github.com/gustavomot4/du-corre.git $source
    if ($LASTEXITCODE) { throw "git clone" }
}
$launcher = Join-Path $dest "Du Corre.exe"
& $compiler /nologo /target:winexe /optimize+ /codepage:65001 "/win32icon:$icon" "/out:$dest\Launcher.new.exe" "$PSScriptRoot\Launcher.cs"
if ($LASTEXITCODE) { throw "csc" }
$config = @{ paths = @($paths); data = (Join-Path $root "generated") }
[IO.File]::WriteAllText("$dest/launcher.json", ($config | ConvertTo-Json), $utf8)
[IO.File]::WriteAllText("$dest/python.txt", $python, $utf8)
Copy-Item -LiteralPath "$PSScriptRoot/update.py" -Destination "$dest/update.py" -Force
Move-Item -LiteralPath "$dest\Launcher.new.exe" -Destination $launcher -Force
$shell = New-Object -ComObject WScript.Shell
$link = Join-Path ([Environment]::GetFolderPath("DesktopDirectory")) "Du Corre.lnk"
$shortcut = $shell.CreateShortcut($link)
$shortcut.TargetPath = $launcher
$shortcut.WorkingDirectory = $dest
$shortcut.Arguments = ""
$shortcut.IconLocation = "$launcher,0"
$shortcut.Description = "Atualizar e jogar Du Corre"
$shortcut.Save()
if ($shell.CreateShortcut($link).TargetPath -ne $launcher) { throw $link }
Write-Output $launcher
