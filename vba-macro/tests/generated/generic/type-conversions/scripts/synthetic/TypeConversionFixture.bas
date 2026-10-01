Option Explicit

Sub ExerciseTypeConversions()
    Dim textValue As String
    Dim intValue As Integer
    Dim longValue As Long
    Dim singleValue As Single
    Dim doubleValue As Double
    Dim currencyValue As Currency
    Dim dateValue As Date
    Dim boolValue As Boolean
    Dim byteValue As Byte
    Dim variantValue As Variant
    Dim errorValue As Variant

    textValue = CStr(12)
    intValue = CInt(12.4)
    longValue = CLng(13.2)
    singleValue = CSng(1.5)
    doubleValue = CDbl(2.5)
    currencyValue = CCur(3.5)
    dateValue = CDate(1)
    boolValue = CBool(1)
    byteValue = CByte(4)
    variantValue = CVar("variant")
    errorValue = CVErr(2015)

    If textValue <> "12" Then Err.Raise 5
    If intValue <> 12 Or longValue <> 13 Then Err.Raise 5
    If singleValue <> 1.5 Or doubleValue <> 2.5 Then Err.Raise 5
    If currencyValue <> CCur(3.5) Or dateValue <> CDate(1) Then Err.Raise 5
    If Not boolValue Then Err.Raise 5
    If byteValue <> 4 Then Err.Raise 5
    If variantValue <> "variant" Then Err.Raise 5
    If Not IsError(errorValue) Then Err.Raise 5
End Sub

Sub CheckTypeConversionFixture()
    On Error GoTo fail
    ExerciseTypeConversions
    SetFixtureFlag "__vbamacro_type_conversions_pass", True
    Exit Sub
fail:
    SetFixtureFlag "__vbamacro_type_conversions_fail", True
End Sub

Private Sub SetFixtureFlag(ByVal flagName As String, ByVal flagValue As Boolean)
    On Error Resume Next
    ThisWorkbook.Names(flagName).Delete
    On Error GoTo 0
    ThisWorkbook.Names.Add flagName, "=" & UCase$(CStr(flagValue))
End Sub
