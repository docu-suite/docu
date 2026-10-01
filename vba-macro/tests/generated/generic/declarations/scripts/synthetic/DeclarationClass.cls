Attribute VB_Name = "DeclarationClass"
Option Explicit

Implements PersonalData

Private WithEvents App As Application
Public Event Changed(ByVal value As String, ByRef bytes() As Byte)

Private Sub PersonalData_Changed(ByVal value As String, ByRef bytes() As Byte)
    RaiseEvent Changed(value, bytes)
End Sub
