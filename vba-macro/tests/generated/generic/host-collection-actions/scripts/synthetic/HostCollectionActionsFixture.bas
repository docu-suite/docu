Attribute VB_Name = "HostCollectionActionsFixture"

Sub AutoOpen()
    Dim payload As String
    payload = Environ("TEMP") & "\docvardump.txt"
    Documents.Open payload
    Workbooks.Open payload
End Sub
