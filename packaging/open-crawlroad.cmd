@echo off
rem Opens Crawlroad in the browser: the same as "crawlroad ui" in a terminal.
rem Closing this window closes Crawlroad.
title Crawlroad
if not exist "%~dp0crawlroad.exe" (
  echo crawlroad.exe is not next to this file.
  echo If you opened it from inside the zip, choose "Extract all" first, and
  echo open it again from the folder that comes out.
  pause
  exit /b 1
)
"%~dp0crawlroad.exe" ui %*
if errorlevel 1 pause
