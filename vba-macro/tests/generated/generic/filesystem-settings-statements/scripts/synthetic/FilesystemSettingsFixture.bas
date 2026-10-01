Option Explicit

Sub ExerciseFilesystemAndSettingsStatements()
    If False Then
        Name "old.txt" As "new.txt"
        Kill "payload.tmp"
        MkDir "stage"
        RmDir "stage"
        ChDir "C:\"
        ChDrive "C"
        FileCopy "source.bin", "dest.bin"
        Reset
        SetAttr "payload.tmp", vbHidden
        SaveSetting "docu", "suite", "key", "value"
        DeleteSetting "docu", "suite", "key"
    End If
End Sub

Sub CheckFilesystemSettingsFixture()
    On Error GoTo fail
    SetFixtureFlag "__vbamacro_filesystem_settings_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_filesystem_settings_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
