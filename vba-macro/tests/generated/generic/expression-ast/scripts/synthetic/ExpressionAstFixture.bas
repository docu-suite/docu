Option Explicit

Sub ExerciseExpressions()
    Dim value As Variant
    Dim text As String
    Dim target As Object
    Dim collectionTarget As Object
    Dim typedText$
    Dim typedCount%
    Dim typedLong&
    Dim typedSingle!
    Dim typedDouble#

    Set target = ActiveSheet
    Set collectionTarget = New Collection
    value = (1 + 2) * 3 ^ 2
    text = LCase$(Trim$(" Alpha ")) & ":" & CStr(value)
    text = Replace$(expression:=text, find:="alpha", replace:="beta", compare:=vbTextCompare)
    If text Like "beta:*" And Not (target Is Nothing) Then
        text = "object"
    ElseIf TypeOf target Is Worksheet Then
        text = "worksheet"
    Else
        text = "none"
    End If
    If Not TypeOf collectionTarget Is Collection Then Err.Raise 5

    Mid$(text, 2, 1) = "B"
    Mid(text, 3) = "C"
    If Left$(text, 3) <> "oBC" Then Err.Raise 5

    [A1].Value = "bracketed"
    text = CStr([A1].Value)
    If text <> "bracketed" Then Err.Raise 5

    typedText$ = text
    typedCount% = 7
    typedLong& = typedCount% + 1
    typedSingle! = typedLong& / 2
    typedDouble# = typedSingle! + 0.5
    If typedText$ <> "bracketed" Or typedDouble# <> 4.5 Then Err.Raise 5
End Sub

Sub CheckExpressionAstFixture()
    On Error GoTo fail
    ExerciseExpressions
    SetFixtureFlag "__vbamacro_expression_ast_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_expression_ast_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
