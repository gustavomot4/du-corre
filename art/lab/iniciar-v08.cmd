@echo off
python "%~dp0motor\run.py" %*
if errorlevel 1 pause
