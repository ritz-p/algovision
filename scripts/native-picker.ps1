# Run only in the isolated, interactive Windows UI job.
param([Parameter(Mandatory=$true)][int]$AppId)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class PickerProbe {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr handle);
    [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr handle, uint flag);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder name, int size);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,uint msg,IntPtr w,IntPtr l);
}
'@
$main = (Get-Process -Id $AppId).MainWindowHandle
if (!$main) { throw 'No test window' }
[void][PickerProbe]::SetForegroundWindow($main)
Start-Sleep -Milliseconds 300
if ([PickerProbe]::GetForegroundWindow() -ne $main) { throw 'Test window must have focus' }
[System.Windows.Forms.SendKeys]::SendWait('^s')
for ($i=0; $i -lt 150; $i++) {
    Start-Sleep -Milliseconds 100
    $dialog=[PickerProbe]::GetForegroundWindow()
    if (!$dialog -or $dialog -eq $main -or [PickerProbe]::GetAncestor($dialog,3) -ne $main) { continue }
    $name = [Text.StringBuilder]::new(256)
    [void][PickerProbe]::GetClassName($dialog,$name,256)
    if ($name.ToString() -ne '#32770') { continue }
    # Only dismiss a standard dialog owned by the test process. Never accept a path.
    if (![PickerProbe]::PostMessage($dialog,0x10,[IntPtr]::Zero,[IntPtr]::Zero)) { throw 'Cannot dismiss Save As' }
    Write-Output 'Native Ctrl+S dialog detected'
    exit 0
}
throw 'Save As did not appear over the test window'
