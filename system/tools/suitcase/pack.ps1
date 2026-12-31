# Neo Suitcase / Neo Kofer, for Windows 10 and 11 (step 1560).
#
# Reads how this computer is set and writes it beside itself, into
# suitcase.json. It changes nothing on this computer, sends nothing
# anywhere and needs no administrator. Wi-Fi passwords come along only
# when you say yes.
#
# On Neo: SUITCASE UNPACK (KOFER RASPAKUJ).
#
# GPL-3.0-or-later. Works in Windows PowerShell 5.1.
param(
    [string]$To = $PSScriptRoot,
    # Yes to a question before it is asked: wifi, fonts, or none.
    [string]$With = ''
)
$ErrorActionPreference = 'SilentlyContinue'
$sr = (Get-Culture).TwoLetterISOLanguageName -in 'sr', 'hr', 'bs'

function Say([string]$s, [string]$e) { if ($sr) { Write-Host $s } else { Write-Host $e } }

function Ask([string]$what, [string]$s, [string]$e) {
    if ($With) { return ($With -split ',') -contains $what }
    $a = Read-Host $(if ($sr) { "$s [d/N]" } else { "$e [y/N]" })
    return $a -match '^\s*(d|da|y|yes)\s*$'
}

# One value of the registry as text, '' when there is none.
function Reg([string]$path, [string]$name) {
    $k = Get-ItemProperty -LiteralPath "Registry::$path" -Name $name
    if ($null -eq $k) { return '' }
    return [string]$k.$name
}

$cp = 'HKEY_CURRENT_USER\Control Panel'
$cv = 'HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion'

# The wheel's direction stands beside the mouse itself; one that is
# connected now tells first.
function Get-Flip {
    $mice = @(Get-PnpDevice -Class Mouse -PresentOnly | ForEach-Object { $_.InstanceId })
    foreach ($id in $mice) {
        $v = Reg "HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\$id\Device Parameters" 'FlipFlopWheel'
        if ($v -ne '') { return $v }
    }
    return ''
}

# 0xAABBGGRR as RRGGBB.
function Get-Accent {
    $v = Reg 'HKEY_CURRENT_USER\Software\Microsoft\Windows\DWM' 'AccentColor'
    if ($v -eq '') { return '' }
    $n = [int64]$v
    if ($n -lt 0) { $n += 4294967296 }
    return '{0:X2}{1:X2}{2:X2}' -f ($n -band 255), (($n -shr 8) -band 255), (($n -shr 16) -band 255)
}

function Get-Keyboards {
    $list = @()
    foreach ($n in 1..4) {
        $id = Reg 'HKEY_CURRENT_USER\Keyboard Layout\Preload' "$n"
        if ($id -eq '') { break }
        $other = Reg 'HKEY_CURRENT_USER\Keyboard Layout\Substitutes' $id
        $list += $(if ($other) { $other } else { $id })
    }
    return $list
}

# The programs as Settings > Apps names them.
function Get-Programs {
    $keys = 'HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
        'HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
        'HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
    $names = foreach ($k in $keys) {
        Get-ItemProperty -Path "Registry::$k" |
            Where-Object { $_.DisplayName -and -not $_.SystemComponent -and -not $_.ParentKeyName } |
            ForEach-Object { $_.DisplayName.Trim() }
    }
    return @($names | Sort-Object -Unique | Select-Object -First 400)
}

function Get-Pinned {
    $d = Join-Path $env:APPDATA 'Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar'
    return @(Get-ChildItem -LiteralPath $d -Filter '*.lnk' | ForEach-Object { $_.BaseName })
}

function Get-Default([string]$what) {
    Reg "HKEY_CURRENT_USER\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\$what\UserChoice" 'ProgId'
}

Say 'Neo Kofer: spakuj ovaj računar.' 'Neo Suitcase: pack this computer.'
Say 'Samo čita. Ništa ne menja i ništa ne šalje; sve ostaje u ovoj fascikli.' `
    'It only reads. It changes nothing and sends nothing; all of it stays in this folder.'
Say 'Uzima: miš, tastaturu, sat i datum, pozadinu, boju, prikačene programe,' 'It takes: the mouse, the keyboard, the clock and date, the wallpaper,'
Say '  spisak programa, obeleživače i gde je pošta.' '  the colour, the pinned programs, the list of programs, bookmarks, and where the mail is.'
Write-Host ''
$wifi = Ask 'wifi' 'I Wi-Fi mreže SA LOZINKAMA? Biće čitljive svakome ko ima ovaj stik.' `
    'Wi-Fi networks WITH PASSWORDS too? Anyone who has this stick can read them.'
$fonts = Ask 'fonts' 'I slova (fontove) koja si sam instalirao?' 'The fonts you installed yourself too?'

$null = New-Item -ItemType Directory -Force -Path $To
$case = [ordered]@{
    suitcase     = '1'
    from         = 'Windows'
    computer     = [string]$env:COMPUTERNAME
    packed       = (Get-Date -Format 'yyyy-MM-dd HH:mm')
    wheel_flip   = [string](Get-Flip)
    wheel_lines  = Reg "$cp\Desktop" 'WheelScrollLines'
    double_click = Reg "$cp\Mouse" 'DoubleClickSpeed'
    mouse_speed  = Reg "$cp\Mouse" 'MouseSensitivity'
    mouse_accel  = Reg "$cp\Mouse" 'MouseSpeed'
    mouse_left   = Reg "$cp\Mouse" 'SwapMouseButtons'
    key_delay    = Reg "$cp\Keyboard" 'KeyboardDelay'
    key_speed    = Reg "$cp\Keyboard" 'KeyboardSpeed'
    time_format  = Reg "$cp\International" 'sTimeFormat'
    date_format  = Reg "$cp\International" 'sShortDate'
    region       = Reg "$cp\International" 'LocaleName'
    keyboards    = @(Get-Keyboards)
    accent       = [string](Get-Accent)
    dark         = $(if ((Reg "$cv\Themes\Personalize" 'AppsUseLightTheme') -eq '0') { '1' } else { '0' })
    wallpaper    = ''
    browser      = [string](Get-Default 'https')
    mail         = [string](Get-Default 'mailto')
    pinned       = @(Get-Pinned)
    programs     = @(Get-Programs)
    bookmarks    = @()
    wifi         = @()
    fonts        = @()
    mail_files   = @()
}

# The wallpaper: the copy Windows keeps, else the file itself.
$pic = Join-Path $env:APPDATA 'Microsoft\Windows\Themes\TranscodedWallpaper'
if (-not (Test-Path -LiteralPath $pic)) { $pic = Reg "$cp\Desktop" 'WallPaper' }
if ($pic -and (Test-Path -LiteralPath $pic -PathType Leaf)) {
    Copy-Item -LiteralPath $pic -Destination (Join-Path $To 'wallpaper.jpg') -Force
    if ($?) { $case.wallpaper = 'wallpaper.jpg' }
}

# Bookmarks, as the browsers keep them.
foreach ($b in @(('Chrome', 'Google\Chrome'), ('Edge', 'Microsoft\Edge'), ('Brave', 'BraveSoftware\Brave-Browser'))) {
    $f = Join-Path $env:LOCALAPPDATA "$($b[1])\User Data\Default\Bookmarks"
    if (Test-Path -LiteralPath $f) {
        Copy-Item -LiteralPath $f -Destination (Join-Path $To "bookmarks-$($b[0]).json") -Force
        if ($?) { $case.bookmarks += $b[0] }
    }
}

if ($wifi) {
    $d = Join-Path $To 'wifi'
    $null = New-Item -ItemType Directory -Force -Path $d
    $null = netsh.exe wlan export profile "folder=$d" key=clear
    $case.wifi = @(Get-ChildItem -LiteralPath $d -Filter '*.xml' | ForEach-Object {
            ([xml](Get-Content -LiteralPath $_.FullName -Raw)).WLANProfile.name
        })
}

if ($fonts) {
    $from = Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Fonts'
    $d = Join-Path $To 'fonts'
    foreach ($f in @(Get-ChildItem -LiteralPath $from -File | Where-Object { $_.Extension -in '.ttf', '.otf' })) {
        $null = New-Item -ItemType Directory -Force -Path $d
        Copy-Item -LiteralPath $f.FullName -Destination $d -Force
        if ($?) { $case.fonts += $f.Name }
    }
}

# Where the mail is; the files themselves stay here, they are large.
$docs = [Environment]::GetFolderPath('MyDocuments')
$mail = @(Get-ChildItem -LiteralPath $docs -Filter '*.pst' -File -Recurse -Depth 3)
$mail += @(Get-ChildItem -LiteralPath (Join-Path $env:LOCALAPPDATA 'Microsoft\Outlook') -Filter '*.ost' -File)
$case.mail_files = @($mail | Where-Object { $_ } | ForEach-Object { '{0} ({1} MB)' -f $_.FullName, [math]::Ceiling($_.Length / 1MB) })
$bird = Join-Path $env:APPDATA 'Thunderbird\Profiles'
if (Test-Path -LiteralPath $bird) { $case.mail_files += @(Get-ChildItem -LiteralPath $bird -Directory | ForEach-Object { $_.FullName }) }

$text = $case | ConvertTo-Json -Depth 3
$out = Join-Path $To 'suitcase.json'
try {
    [IO.File]::WriteAllText($out, $text, (New-Object Text.UTF8Encoding $false))
} catch {
    Say "Ne može da upiše $out. Da li je stik zaključan?" "Cannot write $out. Is the stick locked?"
    exit 1
}

Write-Host ''
Say "Spakovano: $out" "Packed: $out"
Say "  programa $($case.programs.Count), prikačenih $($case.pinned.Count), Wi-Fi mreža $($case.wifi.Count), fontova $($case.fonts.Count)" `
    "  programs $($case.programs.Count), pinned $($case.pinned.Count), Wi-Fi networks $($case.wifi.Count), fonts $($case.fonts.Count)"
Say 'Lozinke iz pregledača ne uzimam. Izvezi ih sam: Podešavanja > Lozinke > Izvezi, pa ih posle obriši.' `
    'Passwords in browsers are not taken. Export them yourself: Settings > Passwords > Export, and delete the file after.'
Say 'Na Neo-u: Neo meni > Dolazim sa…, ili KOFER RASPAKUJ.' "On Neo: Neo menu > I'm coming from…, or SUITCASE UNPACK."
if (-not $With) { $null = Read-Host $(if ($sr) { 'Enter zatvara' } else { 'Enter closes' }) }
exit 0
