Option Explicit

Sub ExerciseFileIo()
    Dim line As String

    Open "payload.txt" For Output Access Write Lock Write As #1 Len = 32
    Write #1, "hello", line
    Print #1, "tail"
    Close #1

    Open "payload.txt" For Input As #2
    Line Input #2, line
    Close #2

    Open "payload.bin" For Binary Access Read Lock Read As #3
    Get #3, , line
    Close #3

    Open "payload.dat" For Random Shared As #4 Len = Len(line)
    Lock #4, 1 To 2
    Put #4, 1, line
    Unlock #4, 1 To 2
    Close #4
End Sub

Sub CheckFileIoFixture()
    On Error GoTo fail
    Dim path As String
    Dim line As String
    path = Environ$("TEMP") & "\vbamacro-file-io-fixture.txt"

    Open path For Output Access Write Lock Write As #1
    Print #1, "fixture"
    Close #1

    Open path For Input As #2
    Line Input #2, line
    Close #2

    If line = "fixture" Then
        SetFixtureFlag "__vbamacro_file_io_pass", True
    Else
        SetFixtureFlag "__vbamacro_file_io_fail", True
    End If
cleanup:
    On Error Resume Next
    Kill path
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_file_io_fail", True
    Resume cleanup
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
