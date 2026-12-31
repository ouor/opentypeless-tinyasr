# Copies the TinyASR language packs next to the app sources and checks their hashes.
param(
  [string]$From = (Join-Path $PSScriptRoot '../../../qnn/tinyasr-qnn/artifacts/release/windows-v0.1.2')
)
$ErrorActionPreference = 'Stop'
$to = Join-Path $PSScriptRoot '../../src-tauri/fork-assets/tinyasr'
$files = [ordered]@{
  'ko.tzf'                   = 'e35c44fd5da9f41daed7a7a2f18ef5cf3c00946a828de698258a28dce367dc4b'
  'ja.tzf'                   = 'a26b9d0a81371d26fd8bb53feff6488051496d9843da86a74f5838dc560b6da8'
  'zh.tzf'                   = '77e634e6b16298862169df056b9f279dc9d4fd13f982eccc4f690c86a35e1bdd'
  'en-ru-uk.tzf'             = '78ab8bfdf294829dcc804ec9403283bb9ce4e69483ea59812c49ea5934b7ee69'
  'THIRD-PARTY-LICENSES.txt' = 'e33fb5f5ea3ccecf1bf929b04f6e50495f5fc14f3b3d8bb132d239b7ce8387e4'
}
New-Item -ItemType Directory -Force $to | Out-Null
foreach ($name in $files.Keys) {
  $target = Join-Path $to $name
  $current = if (Test-Path $target) { (Get-FileHash $target -Algorithm SHA256).Hash }
  if ($current -eq $files[$name]) { continue }
  Copy-Item (Join-Path $From $name) $target
  if ((Get-FileHash $target -Algorithm SHA256).Hash -ne $files[$name]) { throw "Unexpected contents: $name" }
}
