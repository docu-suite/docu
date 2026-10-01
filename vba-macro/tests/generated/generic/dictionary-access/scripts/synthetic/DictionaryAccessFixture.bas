Attribute VB_Name = "DictionaryAccessFixture"

Sub ExerciseDictionaryAccess()
    Dim target As Object
    Dim value As Variant

    value = target!Name
    target!Name = value
    value = target!Items(1)
    target!Items(2) = value
End Sub
