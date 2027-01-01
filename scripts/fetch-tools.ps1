# Downloads the programs Decant bundles, from their official GitHub releases,
# and checks each one against a pinned SHA-256 before unpacking it.
#
# -Full, which is the default, fetches everything. -Slim leaves out the large ones that Decant can
# fetch by itself the first time they're needed (src-tauri/src/extras.rs), for a smaller installer.
param([switch]$Slim, [switch]$Full)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
if ($Slim -and $Full) { throw 'Choose either -Slim or -Full.' }
$dest = Join-Path $PSScriptRoot '..\src-tauri\tools'
New-Item -ItemType Directory -Force $dest | Out-Null
$dest = (Resolve-Path $dest).Path
$notices = Join-Path $dest 'licenses'
New-Item -ItemType Directory -Force $notices | Out-Null

$tools = @(
    @{ Files = @('ffmpeg.exe'); Notice = 'LICENSE'; As = 'GPL-3.0.txt'; Sha = 'b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd'
       Url = 'https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip' }
    @{ Files = @('yt-dlp.exe'); Sha = '4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6'
       Url = 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe' }
    @{ Later = $true; Files = @('deno.exe'); Sha = 'a450f28de01bcad49005eb4a1963883e871c19a0a1f642292882e5d079f3482d'
       Url = 'https://github.com/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip' }
    @{ Later = $true; Files = @('pandoc.exe'); Sha = 'e2a4ef90759932b574f4e4afcf624b7f8b9b14cbba8744e86266a9096d351247'
       Url = 'https://github.com/jgm/pandoc/releases/download/3.15/pandoc-3.15-windows-x86_64.zip' }
    @{ Files = @('qpdf.exe', 'qpdf30.dll', 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'); Sha = '1923ff288877af3ed67dcf3cfa2ef17eebb7e7b230f6775beeb2aa85dbd6cdad'
       Url = 'https://github.com/qpdf/qpdf/releases/download/v12.4.4/qpdf-12.4.4-msvc64.zip' }
    @{ Later = $true; Files = @('whisper-cli.exe', 'whisper.dll', 'ggml.dll', 'ggml-base.dll', 'ggml-cpu-x64.dll', 'ggml-cpu-sse42.dll', 'ggml-cpu-sandybridge.dll', 'ggml-cpu-haswell.dll', 'ggml-cpu-skylakex.dll', 'ggml-cpu-cannonlake.dll', 'ggml-cpu-cascadelake.dll', 'ggml-cpu-icelake.dll', 'ggml-cpu-alderlake.dll'); Sha = '49dcc16de826f20bd53d44f947a1ae49dfa81f86cad67a64d80820cb192d674a'
       Url = 'https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.2/whisper-bin-x64.zip' }
    @{ Files = @('pdfium.dll'); Notice = 'LICENSE'; As = 'PDFium.txt'; Sha = '836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6'
       Url = 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8179/pdfium-win-x64.tgz' }
)

if ($Slim) {
    # Whatever is in the folder goes into the installer. Nothing is deleted here, since somebody may want it back.
    $extra = @($tools | Where-Object { $_.Later } | ForEach-Object { $_.Files } | Where-Object { Test-Path (Join-Path $dest $_) })
    if ($extra) { Write-Warning "Still in src-tauri\tools, so the installer won't be slim until you move them out: $($extra -join ', ')" }
    $tools = @($tools | Where-Object { -not $_.Later })
}

$jobs = foreach ($t in $tools) {
    $want = @($t.Files | ForEach-Object { Join-Path $dest $_ }) + @(if ($t.As) { Join-Path $notices $t.As })
    if (-not ($want | Where-Object { -not (Test-Path $_) })) {
        Write-Output "have $($t.Files -join ', ')" | Out-Host; continue
    }
    Start-ThreadJob -ArgumentList $t, $dest, $notices {
        param($t, $dest, $notices)
        $ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
        $tmp = Join-Path ([IO.Path]::GetTempPath()) ("decant-" + [guid]::NewGuid().ToString('n').Substring(0, 8))
        New-Item -ItemType Directory $tmp | Out-Null
        try {
            $file = Join-Path $tmp (Split-Path $t.Url -Leaf)
            Invoke-WebRequest $t.Url -OutFile $file
            $sha = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
            if ($sha -ne $t.Sha) { throw "Checksum mismatch for $($t.Url): got $sha" }
            if ($file -match '\.(zip|tgz)$') {
                & "$env:SystemRoot\System32\tar.exe" -xf $file -C $tmp
                if ($LASTEXITCODE) { throw "Couldn't unpack $file" }
            }
            foreach ($f in $t.Files | Where-Object { -not (Test-Path (Join-Path $dest $_)) }) {
                $found = Get-ChildItem $tmp -Recurse -Filter $f | Select-Object -First 1
                Copy-Item $found.FullName (Join-Path $dest $f)
            }
            if ($t.As) { 
                # The main licence, plus the folder of licences for the parts inside it if there is one.
                $texts = @(Get-ChildItem $tmp -Recurse -File -Filter $t.Notice | Select-Object -First 1) + @(Get-ChildItem $tmp -Recurse -File | Where-Object { $_.Directory.Name -eq 'licenses' })
                ($texts | ForEach-Object { "== $($_.BaseName)`n`n$(Get-Content $_.FullName -Raw)" }) -join "`n`n" | Set-Content (Join-Path $notices $t.As)
            }
            "fetched $($t.Files -join ', ')"
        } finally { Remove-Item $tmp -Recurse -Force }
    }
}
if ($jobs) { $jobs | Receive-Job -Wait -AutoRemoveJob }
