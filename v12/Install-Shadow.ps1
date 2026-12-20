#Requires -Version 7.2
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$Workbook,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$EngineSha256,
 [string]$Engine = (Join-Path $PSScriptRoot 'wellforge-bha.exe')
)
$ErrorActionPreference='Stop'
$source=(Resolve-Path -LiteralPath $Workbook).Path
$exe=(Resolve-Path -LiteralPath $Engine).Path
if (-not $IsWindows -or [IO.Path]::GetExtension($source) -ne '.xlsx') {throw 'Requires Windows desktop Excel and a saved XLSX baseline.'}
if ((Get-FileHash -LiteralPath $exe).Hash -ne $EngineSha256) {throw 'Engine hash mismatch'}
$dir=Join-Path ([IO.Path]::GetDirectoryName($source)) ('WellForge-v12-'+[guid]::NewGuid().ToString('N'))
$null=New-Item -ItemType Directory -Path $dir
Copy-Item -LiteralPath $exe -Destination (Join-Path $dir 'wellforge-bha.exe')
$module=Join-Path $dir 'WellForgeSweep.bas'
$code=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'WellForgeSweep.bas') -Raw
$code.Replace('@ENGINE_SHA256@',$EngineSha256.ToUpperInvariant()) | Set-Content -LiteralPath $module -Encoding ascii
$dest=Join-Path $dir 'WellForge-v12-shadow.xlsm'
$excel=$null
$book=$null
try {
 $excel=New-Object -ComObject Excel.Application
 $excel.Visible=$false
 $excel.DisplayAlerts=$false
 $excel.EnableEvents=$false
 $book=$excel.Workbooks.Open($source,0,$true)
 $codex=$book.Worksheets.Item('Sweep Codex')
 if ($codex.Range('A62').Text -ne 'A TF 000' -or $codex.Range('A85').Text -ne 'C TF 315') {throw 'Codex layout is missing or changed'}
 $book.SaveAs($dest,52)
 if ($null -eq $book.VBProject) {throw 'Excel policy does not permit VBProject import'}
 $null=$book.VBProject.VBComponents.Import($module)
 $book.Save()
 $macro="'WellForge-v12-shadow.xlsm'!WellForgeSweep.RunSweepV12"
 $null=$excel.Run($macro)
 $excel.CalculateFullRebuild()
 if ($excel.WorksheetFunction.CountIf($codex.Range('H62:H85'),'MATCH') -ne 24) {throw 'Excel parity failed'}
 $before=$codex.Range('B62:G85').Value2 | ConvertTo-Json -Compress
 $orig=$book.Worksheets.Item('200 ft BHA').Range('H21').Formula
 try {
  $book.Worksheets.Item('200 ft BHA').Range('H21').Value2=-1.0
  $rejected=$false
  try {$null=$excel.Run($macro)} catch {$rejected=$true}
  if (-not $rejected -or $before -ne ($codex.Range('B62:G85').Value2 | ConvertTo-Json -Compress)) {throw 'Failure rollback check failed'}
 } finally {
  $book.Worksheets.Item('200 ft BHA').Range('H21').Formula=$orig
 }
 $null=$excel.Run($macro)
 if ($excel.WorksheetFunction.CountIf($codex.Range('H62:H85'),'MATCH') -ne 24) {throw 'Recovery failed'}
 $codex.Range('B5').Value2="Rust EXE matched 24 cases. Engine SHA256 $EngineSha256"
 $book.Save()
 $book.Close($false)
 $book=$null
 $book=$excel.Workbooks.Open($dest,0,$true)
 if ($excel.WorksheetFunction.CountIf($book.Worksheets.Item('Sweep Codex').Range('H62:H85'),'MATCH') -ne 24) {throw 'Reopen failed'}
 [ordered]@{status='shadow-pass';path=$dest;engine=$EngineSha256;baseline=(Get-FileHash -LiteralPath $source).Hash;rollback=$true;cases=24} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $dir 'acceptance.json')
 Write-Output $dest
} finally {
 if ($book) {$book.Close($false)}
 if ($excel) {$excel.Quit();[void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($excel)}
}
