# Serves the folder this script lives in (dist-web) over HTTP and opens the
# default browser.
#
#   powershell -ExecutionPolicy Bypass -File serve.ps1
#   powershell -ExecutionPolicy Bypass -File serve.ps1 -Port 8080 -NoOpen
#
# Browsers refuse an ES module import and a wasm fetch from file://, so the
# built page only runs from an HTTP origin (docs/ARCHITECTURE.md 9).
# A loopback TcpListener keeps this free of Python, admin rights, URL ACLs and
# firewall prompts; requests are answered one at a time, which is enough for
# the four files the page asks for.
#
# Trunk copies this script (and serve.cmd) into dist-web, so the built folder
# is self-contained: double-click serve.cmd there and the page opens.
param(
    [int]$Port = 8001,
    [switch]$NoOpen
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot

if (-not (Test-Path (Join-Path $root 'index.html'))) {
    throw "no index.html next to serve.ps1; run tools/build_wasm.ps1 -Release first"
}
$root = (Resolve-Path $root).Path

$contentTypes = @{
    '.html'  = 'text/html; charset=utf-8'
    '.css'   = 'text/css; charset=utf-8'
    '.js'    = 'text/javascript; charset=utf-8'
    '.wasm'  = 'application/wasm'
    '.json'  = 'application/json'
    '.png'   = 'image/png'
    '.jpg'   = 'image/jpeg'
    '.jpeg'  = 'image/jpeg'
    '.svg'   = 'image/svg+xml'
    '.ico'   = 'image/x-icon'
    '.woff2' = 'font/woff2'
}

function Test-PortFree([int]$candidate) {
    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $candidate)
    try {
        $listener.Start()
        return $true
    } catch {
        return $false
    } finally {
        $listener.Stop()
    }
}

function Send-Text($stream, [int]$status, [string]$reason, [string]$body) {
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($body)
    $head = "HTTP/1.1 $status $reason`r`nContent-Type: text/plain; charset=utf-8`r`n" +
        "Content-Length: $($bytes.Length)`r`nConnection: close`r`n`r`n"
    $header = [System.Text.Encoding]::ASCII.GetBytes($head)
    $stream.Write($header, 0, $header.Length)
    $stream.Write($bytes, 0, $bytes.Length)
}

function Send-File($stream, [string]$path, [string]$type, [bool]$headOnly) {
    $file = [System.IO.File]::OpenRead($path)
    try {
        $head = "HTTP/1.1 200 OK`r`nContent-Type: $type`r`nContent-Length: $($file.Length)`r`n" +
            "Cache-Control: no-store`r`nConnection: close`r`n`r`n"
        $header = [System.Text.Encoding]::ASCII.GetBytes($head)
        $stream.Write($header, 0, $header.Length)
        if (-not $headOnly) { $file.CopyTo($stream) }
    } finally {
        $file.Dispose()
    }
}

function Invoke-Request($client) {
    # An idle preconnect must not stall the single request loop for long.
    $client.ReceiveTimeout = 1000
    $stream = $client.GetStream()
    $buffer = New-Object byte[] 8192
    $request = ''
    while ($request.Length -lt 16384) {
        $read = $stream.Read($buffer, 0, $buffer.Length)
        if ($read -le 0) { break }
        $request += [System.Text.Encoding]::ASCII.GetString($buffer, 0, $read)
        if ($request.Contains("`r`n`r`n")) { break }
    }
    if (-not $request) { return }

    $parts = ($request -split "`r`n")[0] -split ' '
    if ($parts.Length -lt 2) {
        Send-Text $stream 400 'Bad Request' 'malformed request'
        return
    }
    $method = $parts[0].ToUpperInvariant()
    if ($method -ne 'GET' -and $method -ne 'HEAD') {
        Send-Text $stream 405 'Method Not Allowed' 'only GET and HEAD are served'
        return
    }

    $target = $parts[1]
    $query = $target.IndexOf('?')
    if ($query -ge 0) { $target = $target.Substring(0, $query) }
    $target = [System.Uri]::UnescapeDataString($target)
    if ($target.EndsWith('/')) { $target += 'index.html' }

    $relative = $target.TrimStart('/').Replace('/', '\')
    $path = [System.IO.Path]::GetFullPath((Join-Path $root $relative))
    if (-not $path.StartsWith($root + '\', [System.StringComparison]::OrdinalIgnoreCase)) {
        Send-Text $stream 403 'Forbidden' 'outside the build folder'
        return
    }
    if (-not [System.IO.File]::Exists($path)) {
        Send-Text $stream 404 'Not Found' "no such file: $target"
        return
    }

    $type = $contentTypes[[System.IO.Path]::GetExtension($path).ToLowerInvariant()]
    if (-not $type) { $type = 'application/octet-stream' }
    Send-File $stream $path $type ($method -eq 'HEAD')
}

$free = 0
for ($candidate = $Port; $candidate -lt $Port + 10; $candidate++) {
    if (Test-PortFree $candidate) { $free = $candidate; break }
}
if ($free -eq 0) { throw "no free port between $Port and $($Port + 9)" }

$url = "http://127.0.0.1:$free/"
$listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $free)
$listener.Start()
try {
    Write-Host "serving $root at $url"
    Write-Host 'press Ctrl+C to stop'
    if (-not $NoOpen) { Start-Process $url }
    while ($true) {
        if (-not $listener.Pending()) {
            Start-Sleep -Milliseconds 25
            continue
        }
        $client = $listener.AcceptTcpClient()
        try {
            Invoke-Request $client
        } catch {
            # A client that hangs up mid-request is not an error worth printing.
        } finally {
            $client.Close()
        }
    }
} finally {
    $listener.Stop()
}
