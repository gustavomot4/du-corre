@echo off
python "%~dp0run.py" --streetscape %*
if errorlevel 1 pause
