Option Explicit
Dim service, task, instance, failure
On Error Resume Next
Set service = CreateObject("Schedule.Service")
If Err.Number = 0 Then service.Connect
If Err.Number = 0 Then Set task = service.GetFolder("\").GetTask("WebCodex Elevated Manual")
If Err.Number = 0 Then Set instance = task.Run(Empty)
failure = Err.Number
On Error GoTo 0
If failure <> 0 Then
    MsgBox "WebCodex could not open its window (" & Hex(failure) & "). Please use the tray icon.", vbExclamation, "WebCodex Desktop"
    WScript.Quit 1
End If
WScript.Quit 0