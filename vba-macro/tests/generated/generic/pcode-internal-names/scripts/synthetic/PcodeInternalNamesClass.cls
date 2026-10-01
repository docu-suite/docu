Attribute VB_Name = "PcodeInternalNamesClass"
Option Explicit

Private WithEvents App As Application

Public Sub ExerciseInternalNames()
    Dim stream As Object
    Dim mask As Long

    Set App = Application
    Set stream = CreateObject("ADODB.Stream")
    mask = 1 Xor 2

    With stream
        .Open
        .Write "abc"
        .Close
    End With
End Sub
