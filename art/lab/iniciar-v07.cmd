@echo off
python "%~dp0run.py" --night %*
if errorlevel 1 pause
