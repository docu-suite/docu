Attribute VB_Name = "FormLifecycleFixture"
Option Explicit

Sub ExerciseFormLifecycle()
    Load LifecycleForm
    Unload LifecycleForm
End Sub

Sub CheckFormLifecycleFixture()
    On Error GoTo fail
    ExerciseFormLifecycle
    SetFixtureFlag "__vbamacro_form_lifecycle_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_form_lifecycle_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
