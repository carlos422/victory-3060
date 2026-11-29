@echo off
rem victory-3060: the preset measured on an RTX 3060 (docs\victory-3060.md).
rem Usage: Play-3060.cmd "<path to the game exe>"
if "%~1"=="" (
  echo Usage: %~nx0 "path\to\game.exe"
  exit /b 1
)
set "VICTORY_HOME=%USERPROFILE%\AppData\LocalLow\victory-nv"
if not exist "%VICTORY_HOME%\tmp" mkdir "%VICTORY_HOME%\tmp"
set "TEMP=%VICTORY_HOME%\tmp"
set "TMP=%VICTORY_HOME%\tmp"
set "EXE=%~dp0target\release\victory.exe"
if exist "%~dp0victory.exe" set "EXE=%~dp0victory.exe"
rem Low integrity: the game cannot write to its own files or anywhere outside LocalLow.
icacls "%EXE%" /setintegritylevel low >nul
"%EXE%" play "%~1" --series-s --dlss off --set VICTORY_RENDERER_TEMPORAL=1 --set VICTORY_CARD_AWAKE=0 --set VICTORY_AMBIENT_LEAN=7 --set VICTORY_GATHER_FRAME=1 --set VICTORY_FLOAT_FAST=23 --set VICTORY_STORE_BESIDE=1 --set VICTORY_WATER_LIGHT=0
