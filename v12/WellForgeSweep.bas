Attribute VB_Name = "WellForgeSweep"
Option Explicit
Private busy As Boolean
Private Const TrustedHash As String = "@ENGINE_SHA256@"

Private Function Num(ByVal v As Variant) As String
    Dim t As String
    If IsError(v) Or IsEmpty(v) Then Err.Raise 5, , "Missing numerical value"
    If VarType(v) <> vbDouble And VarType(v) <> vbLong And VarType(v) <> vbInteger Then Err.Raise 5, , "Expected a numerical cell"
    t = Trim$(Str$(CDbl(v)))
    If Left$(t, 1) = "." Then t = "0" & t
    If Left$(t, 2) = "-." Then t = "-0" & Mid$(t, 2)
    Num = t
End Function

Private Function Arr(ParamArray vals() As Variant) As String
    Dim v As Variant, t As String
    For Each v In vals
        t = t & "," & Num(v)
    Next
    Arr = "[" & Mid$(t, 2) & "]"
End Function

Private Function Mesh(ByVal kind As String) As String
    Dim w As Worksheet, a As Variant, i As Long, n As Long, t As String
    Set w = ThisWorkbook.Worksheets("Long " & kind & " Grid")
    n = w.Range("B1").Value2
    If n < 2 Or n > 56 Then Err.Raise 5, , "Invalid grid"
    a = w.Range("A18:AB73").Value2
    For i = 1 To n
        t = t & "," & Arr(a(i, 4), a(i, 5), a(i, 7), a(i, 8), a(i, 9), a(i, 10), a(i, 11), a(i, 12), a(i, 13), a(i, 20), a(i, 27), a(i, 28))
    Next
    Mesh = "[" & Mid$(t, 2) & "]"
End Function

Private Function RequestText() As String
    Dim w As Worksheet, d As Worksheet, g As Worksheet, a As Variant, i As Long, t As String, rows(1 To 2001) As String
    Set w = ThisWorkbook.Worksheets("200 ft BHA")
    Set d = ThisWorkbook.Worksheets("DAT Rose")
    Set g = ThisWorkbook.Worksheets("Sweep Geometry")
    If w.Range("B18").Value2 <> "OK" Or d.Range("A10").Value2 <> "Selected surfaces: OK" Then Err.Raise 5, , "Invalid assembly or gauge"
    If w.Range("H17").Value2 <> 200 Then Err.Raise 5, , "Expected a 200 ft sweep"
    a = g.Range("Z11:AB2011").Value2
    For i = 1 To 2001
        rows(i) = Arr(a(i, 1), a(i, 2), a(i, 3))
    Next
    t = "{""version"":12,""coarse"":" & Mesh("Coarse") & ",""fine"":" & Mesh("Fine") & ",""bore"":[" & Join(rows, ",") & "]"
    With g
        t = t & ",""axes"":[" & Arr(.Cells(2, 1).Value2, .Cells(2, 2).Value2, .Cells(2, 3).Value2) & "," & Arr(.Cells(3, 2).Value2, .Cells(3, 3).Value2, .Cells(3, 4).Value2) & "," & Arr(0, .Cells(3, 5).Value2, .Cells(3, 6).Value2) & "]"
    End With
    With w
        t = t & ",""loads"":" & Arr(.Range("H21").Value2, .Range("B4").Value2, .Range("H22").Value2)
        t = t & ",""rho"":" & Num(.Range("H5").Value2) & ",""arc"":" & Num(.Range("H6").Value2)
        t = t & ",""limits"":" & Arr(.Range("B7").Value2, .Range("B8").Value2, .Range("E7").Value2, .Range("H7").Value2, .Range("H8").Value2, .Range("E8").Value2)
    End With
    With d
        t = t & ",""side"":" & Num(.Range("B8").Value2) & ",""base"":" & Num(.Range("B9").Value2) & ",""stations"":["
        For i = 5 To 7
            If i > 5 Then t = t & ","
            t = t & Arr(.Cells(i, 2).Value2, .Cells(i, 3).Value2)
        Next
    End With
    RequestText = t & "]}"
End Function

Private Function ReferenceText() As String
    Dim p As Variant, k As Variant, h As Variant, addr As Variant, w As Worksheet, grid As Worksheet, d As Worksheet
    Dim tab As Variant, react As Variant, i As Long, j As Long, n As Long, a As Long, idx As Long, t As String, allRows As String
    Set d = ThisWorkbook.Worksheets("DAT Rose")
    For Each p In Array("A ", "", "C ")
        For a = 0 To 7
            Set w = ThisWorkbook.Worksheets(p & "TF " & Format$(45 * a, "000"))
            If w.Range("B3").Value2 <> "CONVERGED" Or w.Range("B2").Value2 <> 45 * a Or d.Cells(13 + idx, 7).Value2 <> "GEOMETRIC FIT" Then Err.Raise 5, , "Invalid baseline " & w.Name
            t = ""
            For Each addr In Array("B4", "B5", "B6", "C6", "B7", "C7", "B8", "C8", "B9", "C9")
                t = t & "," & Num(w.Range(addr).Value2)
            Next
            For j = 4 To 6
                t = t & "," & Num(d.Cells(13 + idx, j).Value2)
            Next
            For Each h In Array(511, 1011, 1511, 2011)
                For j = 2 To 5
                    t = t & "," & Num(w.Cells(h, j).Value2)
                Next
            Next
            For Each k In Array("Coarse", "Fine")
                Set grid = ThisWorkbook.Worksheets(p & "Long " & k & " Grid")
                n = grid.Range("B1").Value2
                If n < 2 Or n > 56 Then Err.Raise 5, , "Invalid node count"
                With ThisWorkbook.Worksheets(p & "Sweep " & k & " Pos")
                    tab = .Range("A3:P114").Value2
                    react = .Range("AG3:AN58").Value2
                End With
                For i = 1 To n * 2
                    t = t & "," & Num(tab(i, 1 + a)) & "," & Num(tab(i, 9 + a))
                Next
                For i = 1 To n
                    t = t & "," & Num(react(i, 1 + a))
                Next
            Next
            allRows = allRows & ",[" & Mid$(t, 2) & "]"
            idx = idx + 1
        Next
    Next
    ReferenceText = "[" & Mid$(allRows, 2) & "]"
End Function

Private Function Quote(ByVal path As String) As String
    If InStr(path, """") Or InStr(path, "%") Then Err.Raise 5, , "Invalid path"
    Quote = """" & path & """"
End Function

Private Function Sha(ByVal path As String) As String
    Dim sh As Object, pr As Object, line As String
    Set sh = CreateObject("WScript.Shell")
    Set pr = sh.Exec(Quote(sh.ExpandEnvironmentStrings("%SystemRoot%\System32\certutil.exe")) & " -hashfile " & Quote(path) & " SHA256")
    Do Until pr.StdOut.AtEndOfStream
        line = UCase$(Replace$(Trim$(pr.StdOut.ReadLine), " ", ""))
        If Len(line) = 64 And Not line Like "*[!0-9A-F]*" Then Sha = line
    Loop
    If Len(Sha) <> 64 Then Err.Raise 5, , "Cannot verify SHA256"
End Function

Private Sub PutText(ByVal fs As Object, ByVal path As String, ByVal data As String)
    With fs.CreateTextFile(path, False, False)
        .Write data
        .Close
    End With
End Sub

Public Sub RunSweepV12()
    Dim fs As Object, sh As Object, proc As Object, s As Worksheet, target As Range
    Dim exe As String, root As String, req As String, ref As String, report As String, tbl As String, cmd As String
    Dim started As Date, payload As String, oracle As String, msg As String, old As Variant, previous As Variant, editing As Boolean
    Dim lines As Variant, parts As Variant, i As Long, j As Long, cols As Variant, stage(1 To 24, 1 To 6) As Double
    If busy Then Err.Raise 5, , "Sweep in progress"
    busy = True
    On Error GoTo Failed
    Set s = ThisWorkbook.Worksheets("Sweep Codex")
    Set target = s.Range("B62:G85")
    Set fs = CreateObject("Scripting.FileSystemObject")
    Set sh = CreateObject("WScript.Shell")
    exe = ThisWorkbook.Path & "\wellforge-bha.exe"
    If Sha(exe) <> TrustedHash Then Err.Raise 5, , "Unexpected engine identity"
    Application.CalculateFull
    If Application.CalculationState <> xlDone Then Err.Raise 5, , "Calculation pending"
    payload = RequestText()
    oracle = ReferenceText()
    root = fs.BuildPath(fs.GetSpecialFolder(2), fs.GetTempName)
    fs.CreateFolder root
    req = root & "\input.json": ref = root & "\reference.json"
    report = root & "\report.json": tbl = root & "\cases.tsv"
    PutText fs, req, payload
    PutText fs, ref, oracle
    cmd = Quote(exe) & " sweep-v12 --input " & Quote(req) & " --reference " & Quote(ref) & " --output " & Quote(report) & " --table " & Quote(tbl)
    Set proc = sh.Exec(cmd)
    started = Now
    Do While proc.Status = 0
        DoEvents
        If DateDiff("s", started, Now) > 120 Then
            proc.Terminate
            Err.Raise 5, , "Engine timeout"
        End If
    Loop
    If proc.ExitCode <> 0 Then Err.Raise 5, , Left$(proc.StdErr.ReadAll, 250)
    msg = Replace$(UCase$(fs.OpenTextFile(report, 1).ReadAll), " ", "")
    If InStr(msg, """REQUEST"":""" & Sha(req) & """") = 0 Or InStr(msg, """REFERENCE"":""" & Sha(ref) & """") = 0 Or InStr(msg, """TABLE"":""" & Sha(tbl) & """") = 0 Then Err.Raise 5, , "Report binding failed"
    If RequestText() <> payload Or ReferenceText() <> oracle Then Err.Raise 5, , "Workbook changed during run"
    lines = Split(Replace$(fs.OpenTextFile(tbl, 1).ReadAll, vbCr, ""), vbLf)
    If UBound(lines) <> 24 Or lines(24) <> "" Then Err.Raise 5, , "Invalid row count"
    cols = Array(1, 2, 11, 12, 6, 13)
    For i = 1 To 24
        parts = Split(lines(i - 1), vbTab)
        If UBound(parts) <> 15 Then Err.Raise 5, , "Invalid result width"
        If CLng(parts(0)) <> i Then Err.Raise 5, , "Incorrect case order"
        For j = 1 To 6
            stage(i, j) = Val(parts(cols(j - 1)))
        Next
    Next
    old = target.Value2: previous = s.Range("B6").Value2
    editing = True
    target.Value2 = stage
    s.Calculate
    If Application.WorksheetFunction.CountIf(s.Range("H62:H85"), "MATCH") <> 24 Then Err.Raise 5, , "Excel comparison failed"
    s.Range("B6").Value2 = "Last Windows comparison passed 24/24 at " & Format$(Now, "yyyy-mm-dd hh:nn:ss") & "   |   " & root
    editing = False
    busy = False
    Exit Sub
Failed:
    msg = Err.Description
    On Error Resume Next
    If editing Then
        target.Value2 = old
        s.Range("B6").Value2 = previous
    End If
    busy = False
    On Error GoTo 0
    Err.Raise vbObjectError + 1200, "RunSweepV12", msg
End Sub
