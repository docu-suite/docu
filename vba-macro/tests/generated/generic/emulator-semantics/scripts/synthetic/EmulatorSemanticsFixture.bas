Attribute VB_Name = "EmulatorSemanticsFixture"

Sub AutoOpen()
    Dim path As String
    Set target = GetObject(WidgetForm.Controls(1).Text)
    path = WidgetForm.Controls(2).Value
    path = path + WidgetForm.Controls(0).Text
    If undeclaredLeft And undeclaredRight Then
        MsgBox path + ""
    End If
    target.Run! path, 9861
End Sub

Sub CheckEmulatorSemanticsFixture()
    On Error GoTo fail
    Dim text As String
    Dim maybeEmpty As Variant

    text = ""
    text = text + ""
    If Len(text) <> 0 Then Err.Raise 5
    If Not IsEmpty(maybeEmpty) Then Err.Raise 5
    If IsEmpty(text) Then Err.Raise 5
    If IsEmpty("") Then Err.Raise 5
    If undeclaredLeft Or undeclaredRight Then Err.Raise 5

    SetFixtureFlag "__vbamacro_emulator_semantics_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_emulator_semantics_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
