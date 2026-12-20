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
 if ($book.Worksheets.Item('WOB Sweep').Range('A1').Value2 -ne '200 ft BHA: WOB and toolface matrix') {throw 'Wrong workbook'}
 $book.SaveAs($dest,52)
 $layout=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'SweepCodex.json') -Raw | ConvertFrom-Json -AsHashtable
 $codex=$null
 foreach ($sheet in $book.Worksheets) {if ($sheet.Name -eq 'Sweep Codex') {$codex=$sheet}}
 if ($null -eq $codex) {$codex=$book.Worksheets.Add();$codex.Name='Sweep Codex'}
 elseif ($codex.Range('A1').Text -notlike '*Sweep Codex*') {throw 'Unexpected Codex. Original preserved.'}
 if ($layout.rows.Count -ne 249) {throw 'Incorrect Codex layout'}
 $area=$codex.Range('A1:H249')
 $area.UnMerge()
 $null=$area.ClearContents()
 $block=[object[,]]::new(249,8)
 for ($i=0;$i -lt 249;$i++) {
  $line=$layout.rows[$i]
  for ($j=0;$j -lt $line.Count;$j++) {$block[$i,$j]=$line[$j]}
 }
 $area.Formula=$block
 $area.Font.Name='Calibri'
 $area.Font.Size=11
 $area.VerticalAlignment=-4108
 $area.RowHeight=21
 $area.ColumnWidth=16
 $codex.Columns.Item(1).ColumnWidth=28
 $codex.Columns.Item(2).ColumnWidth=24
 $codex.Columns.Item(8).ColumnWidth=22
 foreach ($n in $layout.bands) {
  $bar=$codex.Range("A$n"+":H$n");$bar.Merge();$bar.Font.Bold=$true;$bar.Font.Color=16777215;$bar.Interior.Color=3158064;$bar.RowHeight=26
 }
 foreach ($n in $layout.titles) {
  $bar=$codex.Range("A$n"+":H$n");$bar.Interior.Color=14936015;$bar.Font.Bold=$true
 }
 foreach ($n in ((3..7)+(87..106))) {
  $note=$codex.Range("B$n"+":H$n");$note.Merge();$note.WrapText=$true;$note.RowHeight=38
 }
 foreach ($n in ((108..189)+(191..249))) {
  $note=$codex.Range("D$n"+":H$n");$note.Merge();$note.WrapText=$true;$note.RowHeight=48
 }
 foreach ($pair in $layout.links) {
  $anchor=$codex.Cells.Item([int]$pair[0],1)
  $null=$codex.Hyperlinks.Add($anchor,'',("'"+$pair[1]+"'!A1"),'Open source',[string]$pair[1])
 }
 foreach ($addr in 'B10:G33','B62:G85') {$codex.Range($addr).NumberFormat='0.00'}
 foreach ($addr in 'F10:F33','B36:G59','F62:F85') {$codex.Range($addr).NumberFormat='0.00E+00'}
 if ($codex.Range('A62').Value2 -ne 'A TF 000' -or $codex.Range('A85').Value2 -ne 'C TF 315') {throw 'Codex layout is missing or changed'}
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
