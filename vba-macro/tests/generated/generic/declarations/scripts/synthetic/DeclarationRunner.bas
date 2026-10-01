Option Explicit

Sub CheckDeclarationsFixture()
    On Error GoTo fail
    ExerciseOptionalParameter True
    ExerciseParamArray "extra", 7
    If EchoText$("suffix") <> "suffix" Then Err.Raise 5
    If AddOne%(4) <> 5 Then Err.Raise 5
    SetFixtureFlag "__vbamacro_declarations_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_declarations_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
