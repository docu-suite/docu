Attribute VB_Name = "PropertyBox"
Option Explicit
Option Compare Text

Private mValue As String
Private mItem As Object

Public Property Get Value() As String
    Value = mValue
End Property

Public Property Let Value(ByVal newValue As String)
    mValue = newValue
End Property

Public Property Set Item(ByVal newItem As Object)
    Set mItem = newItem
End Property

Public Property Get Item() As Object
    Set Item = mItem
End Property
