@echo off
cd /d "%~dp0"
cargo run --jobs 1
if errorlevel 1 pause
