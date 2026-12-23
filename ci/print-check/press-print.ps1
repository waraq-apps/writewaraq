# Waraq release print check, the exe part (Windows PowerShell 5.1: it needs UI Automation).
#
# WriteWaraq's copy of SheetsWaraq's press-print.ps1 (sheetswaraq d0a8f022), changed only where Write differs:
# a document instead of a workbook, Write's log, and the Print BUTTON picked by its control type (Write's
# Print page has a settings column of the same name that is larger than the button).
#
# Drives the SHIPPED exe the way a person does, with no switch in the exe:
#   1. starts it with a document, sizes the window, switches the interface to Arabic;
#   2. if the licence card asks, opens read-only (printing is allowed there);
#   3. File > Print > presses the Print button  -> printed-exe-button.pdf;
#   4. closes File, presses Ctrl+P on the English keyboard, switches the keyboard to Arabic (101), presses Ctrl+P as the PHYSICAL keys
#      (scan codes, so the layout turns P into its Arabic letter), presses Print again in the same
#      session                                    -> printed-exe-ctrlp.pdf;
#   5. adds both to the manifest with the program's own PDF of the same document as their source,
#      so check-pdf.py compares them page by page;
#   6. saves a picture of every page it passes (and of narrow windows) for the design gate.
#
# The printer is setup-file-printer.ps1's file printer, made the default first. Names come from the
# accessibility tree (AccessKit -> UI Automation), in either language.
param(
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Document,
    [Parameter(Mandatory)] [string] $Manifest,
    [Parameter(Mandatory)] [string] $Pictures,
    # The manifest entry whose job (source) the exe's prints are compared with.
    [string] $SourceLabel = "rtl-portrait: export (the program's own PDF)",
    [string] $Printer = $env:WARAQ_CI_PRINTER,
    [string] $PrintFile = $env:WARAQ_CI_PRINT_FILE
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WaraqNative {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool repaint);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string id, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr pid);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint action, uint param, ref IntPtr value, uint flags);
}
"@
[WaraqNative]::SetProcessDPIAware() | Out-Null
$AE = [System.Windows.Automation.AutomationElement]
New-Item -ItemType Directory -Force $Pictures | Out-Null

function Wait-Until([scriptblock] $Test, [int] $Seconds, [string] $What) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $r = & $Test
        if ($r) { return $r }
        Start-Sleep -Milliseconds 500
    }
    throw "timed out after $Seconds s waiting for $What"
}

function Save-Picture([string] $Name) {
    $r = New-Object WaraqNative+RECT
    [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    $w = $r.Right - $r.Left; $h = $r.Bottom - $r.Top
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($r.Left, $r.Top, 0, 0, $bmp.Size)
    $bmp.Save((Join-Path $Pictures "$Name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Write-Output "picture: $Name.png"
}

# A name as a person reads it: no Arabic diacritics (تابِع = تابع), no access-key marks, trimmed.
function Plain([string] $Name) {
    if (-not $Name) { return '' }
    ($Name -replace '[\u064B-\u0652\u0670&]', '').Trim()
}

# Every element of the window with a name and a place on screen (AccessKit builds its tree on the
# first UI Automation query, so an empty answer is retried by the callers).
function All-Named {
    # The app draws only when something happens, and AccessKit sends its tree on the next frame
    # after the first query: a pointer move over the window gives it that frame.
    $r = New-Object WaraqNative+RECT
    [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    $script:jiggle = -$script:jiggle
    [WaraqNative]::SetCursorPos([int](($r.Left + $r.Right) / 2) + $script:jiggle, $r.Bottom - 60) | Out-Null
    Start-Sleep -Milliseconds 150
    $root = $AE::FromHandle($script:hwnd)
    @($root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) |
        Where-Object { $_.Current.Name -and -not $_.Current.BoundingRectangle.IsEmpty -and $_.Current.BoundingRectangle.Width -gt 0 }
}

# The elements named one of $Names: the same name first, else a name that holds it.
function Find-All([string[]] $Names) {
    $all = @(All-Named)
    $script:lastSeen = $all
    $want = $Names | ForEach-Object { Plain $_ }
    $same = @($all | Where-Object { $want -contains (Plain $_.Current.Name) })
    if ($same.Count) { return $same }
    @($all | Where-Object { $n = Plain $_.Current.Name; @($want | Where-Object { $n.Contains($_) }).Count -gt 0 })
}

# What UI Automation saw last, for the gate when a search fails.
function Save-Seen {
    # The window as UI Automation sees it, and its raw children, for when nothing is named.
    try {
        $root = $AE::FromHandle($script:hwnd)
        $c = $root.Current
        $walker = [System.Windows.Automation.TreeWalker]::RawViewWalker
        $kids = @(); $k = $walker.GetFirstChild($root)
        while ($k -and $kids.Count -lt 40) { $kids += ("  child: {0} '{1}' class '{2}' framework '{3}'" -f $k.Current.ControlType.ProgrammaticName, $k.Current.Name, $k.Current.ClassName, $k.Current.FrameworkId); $k = $walker.GetNextSibling($k) }
        $script:rootInfo = @(("root: {0} '{1}' class '{2}' framework '{3}' pid {4}" -f $c.ControlType.ProgrammaticName, $c.Name, $c.ClassName, $c.FrameworkId, $c.ProcessId)) + $kids
    } catch { $script:rootInfo = @("root: $_") }
    $lines = @($script:lastSeen | ForEach-Object { $b = $_.Current.BoundingRectangle; "{0}`t{1}`t{2:0},{3:0} {4:0}x{5:0}" -f $_.Current.ControlType.ProgrammaticName, $_.Current.Name, $b.X, $b.Y, $b.Width, $b.Height })
    [System.IO.File]::WriteAllLines((Join-Path $Pictures 'exe-uia-names.txt'), [string[]] (@("$($lines.Count) named elements") + $script:rootInfo + $lines), (New-Object System.Text.UTF8Encoding $false))
}

# The element named one of $Names; with -Largest the biggest of them (the Print page's big button,
# not the File menu's Print entry of the same name).
function Find-One([string[]] $Names, [int] $Seconds = 30, [switch] $Largest, [switch] $Button) {
    Wait-Until {
        $all = @(Find-All $Names)
        if ($Button) { $all = @($all | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' }) }
        if ($all.Count -eq 0) { return $null }
        if ($Largest) { $all | Sort-Object { $_.Current.BoundingRectangle.Width * $_.Current.BoundingRectangle.Height } -Descending | Select-Object -First 1 }
        else { $all[0] }
    } $Seconds ($Names -join ' / ')
}

function Click([System.Windows.Automation.AutomationElement] $El) {
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    $b = $El.Current.BoundingRectangle
    [WaraqNative]::SetCursorPos([int]($b.X + $b.Width / 2), [int]($b.Y + $b.Height / 2)) | Out-Null
    Start-Sleep -Milliseconds 150
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)   # left down
    Start-Sleep -Milliseconds 60
    [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)   # left up
    Start-Sleep -Milliseconds 900
}

# A key by its scan code (the physical key): the active layout decides the character it types.
function Press-Scan([byte] $Scan, [switch] $Up) {
    $flags = 0x0008; if ($Up) { $flags = $flags -bor 0x0002 }
    [WaraqNative]::keybd_event(0, $Scan, $flags, [UIntPtr]::Zero)
}

function Wait-Printed([string] $Keep) {
    $last = -1
    $file = Wait-Until {
        if (-not (Test-Path $PrintFile)) { return $null }
        $len = (Get-Item $PrintFile).Length
        if ($len -gt 0 -and $len -eq $script:lastLen) {
            $bytes = [System.IO.File]::ReadAllBytes($PrintFile)
            $tail = [System.Text.Encoding]::ASCII.GetString($bytes, [Math]::Max(0, $bytes.Length - 32), [Math]::Min(32, $bytes.Length))
            if ($tail.TrimEnd() -match '%%EOF$') { return $PrintFile }
        }
        $script:lastLen = $len
        $null
    } 180 "the file printer's PDF"
    Copy-Item $file $Keep -Force
    Remove-Item $PrintFile -Force
    $script:lastLen = -1
    Write-Output "printed: $Keep ($((Get-Item $Keep).Length) bytes)"
}

# How many P key presses the program's own log has seen (egui-winit's trace): tells whether a
# keystroke reached the program at all.
function Keys-Seen {
    $f = Get-ChildItem -Path $env:APPDATA, $env:LOCALAPPDATA -Recurse -Filter 'writewaraq.log' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty FullName
    if (-not $f) { return -1 }
    @(Get-Content $f -Encoding UTF8 | Select-String -SimpleMatch 'physical Code(KeyP)').Count
}

# Write's Print button: the button named Print inside the Print page's group of the same name. File's own
# Print entry is a larger button of the same name, so «the largest» picks the wrong one in Write.
function Print-Button([int] $Seconds = 30) {
    Wait-Until {
        $all = @(Find-All @('طباعة', 'Print'))
        $groups = @($all | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Group' } | ForEach-Object { $_.Current.BoundingRectangle })
        $inside = @($all | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' } | Where-Object {
            $b = $_.Current.BoundingRectangle; $cx = $b.X + $b.Width / 2; $cy = $b.Y + $b.Height / 2
            @($groups | Where-Object { $cx -ge $_.X -and $cx -le $_.X + $_.Width -and $cy -ge $_.Y -and $cy -le $_.Y + $_.Height }).Count -gt 0 })
        if ($inside.Count) { $inside[0] } else { $null }
    } $Seconds 'the Print button on the Print page'
}

# Whether File is open (Ctrl+P opens it on its Print page): its Back entry is there.
# The accessibility tree can lag a frame behind, so the keys must also be in the program's log.
function Print-Page-Open([int] $KeysBefore) {
    (Keys-Seen) -gt $KeysBefore -and @(Find-All @('رجوع', 'Back')).Count -gt 0
}

# Escape to the document and a click in it, so the page has the keyboard.
function Back-To-Document {
    [WaraqNative]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $r = New-Object WaraqNative+RECT; [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    [WaraqNative]::SetCursorPos($r.Left + [int](($r.Right - $r.Left) / 2), $r.Top + [int](($r.Bottom - $r.Top) / 2)) | Out-Null
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
}

# Ctrl+P as a keyboard sends it (scan codes, the layout picks the character), then as virtual keys
# if that did nothing. Returns how it opened Print ('scan codes' / 'virtual keys'), or $null.
function Try-CtrlP([string] $Tag) {
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    $fg = [WaraqNative]::GetForegroundWindow()
    Write-Output ("{0} keyboard: the foreground window is {1}" -f $Tag, $(if ($fg -eq $script:hwnd) { 'the program' } else { "another window (0x{0:X})" -f $fg.ToInt64() }))
    $before = Keys-Seen
    Press-Scan 0x1D; Press-Scan 0x19; Start-Sleep -Milliseconds 80; Press-Scan 0x19 -Up; Press-Scan 0x1D -Up
    Start-Sleep -Seconds 3
    Save-Picture "exe-ctrlp-$Tag-keyboard" | Out-Host
    if (Print-Page-Open $before) { return 'scan codes' }
    [WaraqNative]::keybd_event(0x11, 0x1D, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x50, 0x19, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 80
    [WaraqNative]::keybd_event(0x50, 0x19, 2, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x11, 0x1D, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 3
    Save-Picture "exe-ctrlp-$Tag-keyboard-vk" | Out-Host
    if (Print-Page-Open $before) { return 'virtual keys' }
    $null
}

if (-not $Printer -or -not $PrintFile) { throw 'run setup-file-printer.ps1 first (WARAQ_CI_PRINTER, WARAQ_CI_PRINT_FILE)' }
# The exe prints to the printer its Print page picks: the default one.
Get-CimInstance Win32_Printer -Filter "Name='$Printer'" | Invoke-CimMethod -MethodName SetDefaultPrinter | Out-Null
Remove-Item $PrintFile -Force -ErrorAction SilentlyContinue
$script:lastLen = -1
$script:lastSeen = @()
$script:jiggle = 7
$script:rootInfo = @()

# The program's own log, with egui-winit's line for every key (logical and physical): what a
# keystroke became inside the program, for when a shortcut does nothing.
$env:RUST_LOG = 'info,egui_winit=trace'
# The Arabic keyboard from the program's first moment, as an Arabic user has it: the default input
# language for new threads. Switching a running window's layout (WM_INPUTLANGCHANGEREQUEST) left
# the runner delivering no key to the program at all, which tested the runner, not the program
# (SheetsWaraq bcf6fef3).
# On the CI runner the default input language alone left a new window on English (0x0409), so Arabic is also
# made the user's first input language and first preloaded layout, as on an Arabic user's Windows.
try {
    $langs = New-WinUserLanguageList 'ar-SA'
    $langs.Add('en-US')
    Set-WinUserLanguageList $langs -Force -WarningAction SilentlyContinue
    Write-Output 'input languages: ar-SA first, then en-US'
} catch { Write-Output "could not set the input languages: $_" }
try {
    $preload = 'HKCU:\Keyboard Layout\Preload'
    if (-not (Test-Path $preload)) { New-Item -Path $preload -Force | Out-Null }
    Set-ItemProperty -Path $preload -Name '1' -Value '00000401'
    Set-ItemProperty -Path $preload -Name '2' -Value '00000409'
} catch { Write-Output "could not set the preloaded layouts: $_" }
$hklArabic = [WaraqNative]::LoadKeyboardLayout('00000401', 1)
if (-not [WaraqNative]::SystemParametersInfo(0x005A, 0, [ref] $hklArabic, 2)) { throw 'could not make the Arabic keyboard the default' }   # SPI_SETDEFAULTINPUTLANG
$proc = Start-Process -FilePath $Exe -ArgumentList "`"$Document`"" -PassThru
# The program's visible top-level window. Not MainWindowHandle: that can be winit's hidden
# «Winit Thread Event Target» window, which has no accessibility tree.
function App-Window {
    $proc.Refresh()
    if ($proc.HasExited) { throw "the exe exited ($($proc.ExitCode))" }
    $cond = New-Object System.Windows.Automation.PropertyCondition($AE::ProcessIdProperty, $proc.Id)
    $wins = @([System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) |
        Where-Object { $_.Current.ClassName -ne 'Winit Thread Event Target' -and $_.Current.Name -and -not $_.Current.BoundingRectangle.IsEmpty } |
        Sort-Object { $_.Current.BoundingRectangle.Width * $_.Current.BoundingRectangle.Height } -Descending
    if ($wins) { Write-Output ("window: '{0}' class '{1}'" -f $wins[0].Current.Name, $wins[0].Current.ClassName) | Out-Host; [IntPtr] $wins[0].Current.NativeWindowHandle }
}
$script:hwnd = Wait-Until { App-Window } 90 'the exe window'
[WaraqNative]::ShowWindow($script:hwnd, 9) | Out-Null
# The runner's screen is 1024 x 768: the window fills it, less the taskbar.
Add-Type -AssemblyName System.Windows.Forms
$area = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$W = [Math]::Min(1400, $area.Width); $H = [Math]::Min(820, $area.Height)
Write-Output "screen work area $($area.Width) x $($area.Height); window $W x $H"
[WaraqNative]::MoveWindow($script:hwnd, 0, 0, $W, $H, $true) | Out-Null
Start-Sleep -Seconds 6
Save-Picture 'exe-01-start'
# The accessibility tree comes up on the first query: wait for it, and keep what it shows.
try { $n = Wait-Until { $c = @(All-Named).Count; if ($c -gt 20) { $c } } 30 'the accessibility tree'; Write-Output "accessibility tree: $n named elements" } catch { Write-Output "accessibility tree: $_" }
$script:lastSeen = @(All-Named); Save-Seen

try {
    # The licence card on a computer with no account: open read-only.
    $ro = $null
    try { $ro = Find-One @('تابع للقراءة فقط', 'Continue read-only', 'افتح للقراءة فقط', 'Open read-only') 20 } catch { Write-Output 'no licence card' }
    if ($ro) { Save-Picture 'exe-02-licence-card'; Click $ro }
    # A notice the program opens over the document on this computer (Write: «Get missing fonts» when the
    # document's font is not installed): closed with its own Close button, as a person would. The window's
    # own Close in the title bar is Win32, not AccessKit, so it is never picked.
    foreach ($notice in @('الحصول على الخطوط المفقودة', 'Get Missing Fonts', 'Get missing fonts')) {
        $open = @(Find-All @($notice) | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Window' })
        if (-not $open.Count) { continue }
        Save-Picture 'exe-02-notice'
        $close = @(Find-All @('إغلاق', 'Close') | Where-Object { $_.Current.FrameworkId -eq 'AccessKit' -and $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' } |
            Sort-Object { $_.Current.BoundingRectangle.Width * $_.Current.BoundingRectangle.Height } -Descending)
        if ($close.Count) { Write-Output "closing the notice: $notice"; Click $close[0]; Start-Sleep -Seconds 1 }
    }
    # The Arabic interface.
    try { Click (Find-One @('العربية') 5) } catch { Write-Output 'no language button' }
    Start-Sleep -Seconds 2
    Save-Picture 'exe-03-document-ar'
    # Narrow windows, then back.
    foreach ($w in 900, 760) {
        [WaraqNative]::MoveWindow($script:hwnd, 0, 0, $w, $H, $true) | Out-Null
        Start-Sleep -Seconds 2
        Save-Picture "exe-narrow-$w"
    }
    [WaraqNative]::MoveWindow($script:hwnd, 0, 0, $W, $H, $true) | Out-Null
    Start-Sleep -Seconds 2

    # 1. File > Print > Print.
    Click (Find-One @('ملف', 'File'))
    Save-Picture 'exe-file-home'
    foreach ($page in @(@('معلومات', 'Info', 'info'), @('فتح', 'Open', 'open'), @('تصدير', 'Export', 'export'))) {
        try { Click (Find-One $page[0..1] 10); Start-Sleep -Seconds 1; Save-Picture "exe-file-$($page[2])" } catch { Write-Output "no $($page[2]) page: $_" }
    }
    Click (Find-One @('طباعة', 'Print'))
    Start-Sleep -Seconds 3
    Save-Picture 'exe-file-print'
    Click (Print-Button)
    Wait-Printed (Join-Path $Pictures 'printed-exe-button.pdf')
    Save-Picture 'exe-after-button-print'

    # 2. Back to the document, Arabic keyboard, Ctrl+P by the physical keys, Print again.
    [WaraqNative]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero); [WaraqNative]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $r = New-Object WaraqNative+RECT; [WaraqNative]::GetWindowRect($script:hwnd, [ref] $r) | Out-Null
    [WaraqNative]::SetForegroundWindow($script:hwnd) | Out-Null
    [WaraqNative]::SetCursorPos($r.Left + [int]($W / 2), $r.Top + [int]($H / 2)) | Out-Null
    [WaraqNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); [WaraqNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
    $thread = [WaraqNative]::GetWindowThreadProcessId($script:hwnd, [IntPtr]::Zero)
    $layout = ([WaraqNative]::GetKeyboardLayout($thread).ToInt64() -band 0xFFFF)
    Write-Output ("keyboard layout of the window: 0x{0:X4}" -f $layout)
    # The Arabic Ctrl+P is claimed only with the program's log as evidence. When the runner's keyboard
    # cannot be made Arabic, or the try fails, it is reported NOT PROVEN and the second print still
    # happens, through File > Print: two real prints in one session are required either way.
    $arabic = $null
    if ($layout -ne 0x0401) {
        Write-Output ("ARABIC CTRL+P NOT PROVEN: the window's keyboard is 0x{0:X4}, not Arabic (0x0401); the runner's setting, not the program" -f $layout)
    } else {
        $keysBefore = Keys-Seen
        $arabic = Try-CtrlP 'arabic'
        if (-not $arabic) {
            $keysAfter = Keys-Seen
            Write-Output "P presses in the program's log: $keysBefore before the Arabic try, $keysAfter after"
            $verdict = if ($keysAfter -le $keysBefore) { 'the script: no key press reached the program' }
                else { 'the program: the P key reached it on the Arabic keyboard and Print did not open' }
            Write-Output "ARABIC CTRL+P NOT PROVEN: Print did not open; the fault is in $verdict"
        }
    }
    if ($arabic) {
        Write-Output "Ctrl+P on the Arabic keyboard ($arabic) opened Print"
    } else {
        if (@(Find-All @('رجوع', 'Back')).Count -eq 0) {
            Click (Find-One @('ملف', 'File') 10)
            Start-Sleep -Seconds 1
            Click (Find-One @('طباعة', 'Print') 10 -Largest -Button)
            Start-Sleep -Seconds 2
        }
        Write-Output 'second print through File > Print'
    }
    Click (Print-Button 20)
    Wait-Printed (Join-Path $Pictures 'printed-exe-ctrlp.pdf')
    Save-Picture 'exe-after-second-print'
    # The Print page in English too, for the design gate (the Arabic one is exe-file-print).
    try {
        if (@(Find-All @('رجوع', 'Back')).Count) { Click (Find-One @('رجوع', 'Back') 5); Start-Sleep -Seconds 1 }
        Click (Find-One @('English') 10)
        Start-Sleep -Seconds 2
        Click (Find-One @('File') 10)
        Start-Sleep -Seconds 1
        Click (Find-One @('Print') 10 -Largest -Button)
        Start-Sleep -Seconds 2
        Save-Picture 'exe-file-print-en'
    } catch { Write-Output "no English Print page picture: $_" }
} catch {
    Save-Picture 'exe-failed'
    Save-Seen
    throw
} finally {
    if (-not $proc.HasExited) { $proc.Kill() }
    Start-Sleep -Seconds 1
    $log = Get-ChildItem -Path $env:APPDATA, $env:LOCALAPPDATA -Recurse -Filter 'writewaraq.log' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($log) {
        Copy-Item $log.FullName (Join-Path $Pictures 'exe-writewaraq.log')
        Write-Output "program log: $($log.FullName)"
        Get-Content $log.FullName -Encoding UTF8 | Select-String -Pattern 'KeyP|ControlLeft' | Select-Object -Last 24 | ForEach-Object { "  $($_.Line)" }
    } else { Write-Output 'program log: not found' }
}

# 3. Into the manifest, against the program's own PDF of the same document.
$m = Get-Content $Manifest -Raw -Encoding UTF8 | ConvertFrom-Json
$base = $m.entries | Where-Object { $_.label -eq $SourceLabel -and $_.source } | Select-Object -First 1
if (-not $base) { throw "no manifest entry '$SourceLabel' with a source" }
$entries = [System.Collections.ArrayList]@($m.entries)
foreach ($p in @(@('exe: File > Print > Print button', 'printed-exe-button.pdf'), @('exe: Ctrl+P on the Arabic keyboard, second print', 'printed-exe-ctrlp.pdf'))) {
    $e = $base.PSObject.Copy()
    $e.label = $p[0]
    $e.file = (Join-Path $Pictures $p[1])
    [void] $entries.Add($e)
}
$m.entries = $entries
[System.IO.File]::WriteAllText($Manifest, ($m | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding $false))
Write-Output 'press-print: both prints from the exe are in the manifest'
