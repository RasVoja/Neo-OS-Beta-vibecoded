@echo off
rem Neo test box (step 811): Neo Boing Platinum OS in a QEMU window on
rem Windows. Put the Neo ISO next to this file and double-click it.
rem A disk file (neo-testbox-disk.img, 2 GB) keeps DH0: between runs.
rem Nothing is sent anywhere.
setlocal
cd /d "%~dp0"
set ISO=
for %%f in (NBPOS-*.iso) do set ISO=%%f
if "%ISO%"=="" if exist neo-boing-platinum-os-lite-x86_64.iso set ISO=neo-boing-platinum-os-lite-x86_64.iso
if "%ISO%"=="" (
  echo No Neo ISO next to this file: put NBPOS-...iso here.
  pause
  exit /b 1
)
set QEMU=%ProgramFiles%\qemu\qemu-system-x86_64.exe
if not exist "%QEMU%" (
  echo QEMU is not installed. Get the Windows installer from https://qemu.weilnetz.de/w64/
  echo and install it in the usual place, %ProgramFiles%\qemu.
  pause
  exit /b 1
)
set FW=%ProgramFiles%\qemu\share\edk2-x86_64-code.fd
if not exist neo-testbox-disk.img "%ProgramFiles%\qemu\qemu-img.exe" create -f raw neo-testbox-disk.img 2G
rem WHPX (Windows Hypervisor Platform) is fast when it is turned on in
rem Windows Features; otherwise QEMU falls back to plain emulation.
echo Neo test box: %ISO%
"%QEMU%" -machine q35 -m 4G -smp 4 -accel whpx,kernel-irqchip=off -accel tcg ^
  -drive if=pflash,format=raw,readonly=on,file="%FW%" ^
  -cdrom "%ISO%" -boot d ^
  -drive file=neo-testbox-disk.img,if=none,id=dh0,format=raw -device nvme,drive=dh0,serial=neo-testbox ^
  -device qemu-xhci -device usb-tablet -device usb-kbd ^
  -device intel-hda -device hda-duplex ^
  -netdev user,id=n0 -device e1000e,netdev=n0 ^
  -name "Neo test box"
endlocal
