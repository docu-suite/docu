Option Explicit
Option Base 1
Option Compare Binary

Sub ExerciseSelectAndWith()
    Dim box As PropertyBox
    Dim value As String
    Set box = New PropertyBox

    With box
        .Value = "alpha"
        value = .Value
    End With

    Select Case value
        Case "alpha", "ALPHA"
            value = "matched"
        Case 1 To 3
            value = "range"
        Case Is >= "z"
            value = "comparison"
        Case Else
            value = "else"
    End Select

    NamedArgumentTarget flagName:="fixture", flagValue:=True
End Sub

Sub NamedArgumentTarget(ByVal flagName As String, Optional ByVal flagValue As Boolean = False)
    If flagValue Then
        flagName = flagName & "-ok"
    End If
End Sub

Sub CheckPropertyOptionSelectWithFixture()
    On Error GoTo fail
    ExerciseSelectAndWith
    SetFixtureFlag "__vbamacro_properties_options_select_with_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_properties_options_select_with_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
