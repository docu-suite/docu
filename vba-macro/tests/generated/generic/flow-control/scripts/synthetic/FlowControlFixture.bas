Option Explicit

Sub ExerciseFlow()
    Dim line As String
    Dim values() As String
    Dim item As Variant
    Dim i As Integer
    Dim j As Integer

    ReDim Preserve values(1 To 3)
    Erase values
    On Error GoTo fail
    On Error Resume Next
    On Error GoTo 0
    On Error GoTo -1
    On 2 GoSub cleanup, numbered
    On 1 GoTo branch_hit, branch_skip
branch_hit:
    line = line & "g"
    GoTo branch_done
branch_skip:
    line = line & "x"
branch_done:
    LSet line = "left"
    RSet line = "right"
    For i = 1 To 3 Step 1
        line = CStr(i)
    Next i
    For Each item In values
        line = CStr(item)
    Next item
    For i = 1 To 2
        For j = 1 To 2
            line = line & CStr(j)
    Next j, i
    Do While Len(line) < 10
        line = line & "."
    Loop
    Do
        line = line & "!"
    Loop Until Len(line) > 12
    Do
        line = line & "?"
    Loop While Len(line) < 15
    While Len(line) < 18
        line = line & "#"
    Wend
    GoSub cleanup
    Resume Next
    Stop
    End
100:
numbered:
    Return
fail:
    Resume done
cleanup:
    Return
done:
End Sub

Sub CheckFlowFixture()
    On Error GoTo fail
    Dim total As Integer
    Dim i As Integer
    Dim j As Integer
    Dim paired As Integer
    Dim exitedFor As Integer
    Dim exitedDo As Integer
    Dim branch As String

    For i = 1 To 3
        total = total + i
    Next i
    For i = 1 To 3
        If i = 2 Then Exit For
        exitedFor = exitedFor + 1
    Next i
    For i = 1 To 2
        For j = 1 To 2
            paired = paired + 1
    Next j, i
    Do While total < 10
        total = total + 1
    Loop
    Do
        total = total + 1
    Loop While total < 11
    Do
        exitedDo = exitedDo + 1
        Exit Do
    Loop
    While total < 12
        total = total + 1
    Wend
    If total = 12 Then branch = "ok": branch = branch & "-tail" Else branch = "bad"
110 branch = branch & "-line"
    branch = branch & "-rem": Rem this comment keeps : colon text inside the comment
    If branch = "ok-tail-line-rem" And total = 12 And paired = 4 And exitedFor = 1 And exitedDo = 1 Then
        SetFixtureFlag "__vbamacro_flow_control_pass", True
    Else
        SetFixtureFlag "__vbamacro_flow_control_fail", True
    End If
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_flow_control_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
