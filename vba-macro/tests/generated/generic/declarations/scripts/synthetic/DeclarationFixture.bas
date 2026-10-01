Option Explicit

DefInt I-N

#Const UseConditionalValue = True
#If UseConditionalValue Then
Private Const ConditionalValue As String = "enabled"
#Else
Private Const ConditionalValue As String = "disabled"
#End If

Private Declare PtrSafe Function MessageBeep Lib "User32" Alias "MessageBeepA" (ByVal kind As Long) As Long

Dim created As New Collection, values(1 To 10) As String

Sub ExerciseOptionalParameter(Optional ByVal flag As Variant = Empty)
Attribute ExerciseOptionalParameter.VB_Description = "optional parameter fixture"
Attribute ExerciseOptionalParameter.VB_ProcData.VB_Invoke_Func = " \n14"
    Dim line As String
    line = CStr(flag)
End Sub

Sub ExerciseParamArray(ParamArray rest() As Variant)
    Dim count As Long
    count = UBound(rest) - LBound(rest) + 1
End Sub

Function EchoText$(ByVal value$)
    EchoText$ = value$
End Function

Function AddOne%(ByVal value%)
    AddOne% = value% + 1
End Function
