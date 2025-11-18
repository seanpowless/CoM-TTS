# Kemosabe TTS Windows Service Installer
# Run as Administrator

param(
    [switch]$Uninstall,
    [switch]$SkipPython,
    [switch]$SkipModels
)

$ErrorActionPreference = "Stop"

# Check for Administrator privileges
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "❌ This script must be run as Administrator" -ForegroundColor Red
    Write-Host "   Right-click PowerShell and select 'Run as Administrator'" -ForegroundColor Yellow
    exit 1
}

$ServiceName = "KemosabeTTS"
$DisplayName = "Kemosabe Text-to-Speech Service"
$InstallPath = "C:\Program Files\Kemosabe\TTS"
$DataPath = "C:\ProgramData\Kemosabe"

Write-Host "🔧 Kemosabe TTS Installer" -ForegroundColor Cyan
Write-Host "   Council of Models Voice Architecture" -ForegroundColor Cyan
Write-Host ""

# Uninstall
if ($Uninstall) {
    Write-Host "🗑️  Uninstalling Kemosabe TTS..." -ForegroundColor Yellow

    # Stop service
    $service = Get-Service -Name $ServiceName -ErrorAction SilentlyContinue
    if ($service) {
        Write-Host "   Stopping service..."
        Stop-Service -Name $ServiceName -Force -ErrorAction SilentlyContinue
        sc.exe delete $ServiceName
        Write-Host "   ✅ Service removed"
    }

    # Remove files (ask for confirmation)
    Write-Host ""
    $confirm = Read-Host "Remove installation files? (y/n)"
    if ($confirm -eq 'y') {
        if (Test-Path $InstallPath) {
            Remove-Item -Path $InstallPath -Recurse -Force
            Write-Host "   ✅ Installation files removed"
        }
    }

    Write-Host ""
    $confirmData = Read-Host "Remove data files (config, logs, models)? (y/n)"
    if ($confirmData -eq 'y') {
        if (Test-Path $DataPath) {
            Remove-Item -Path $DataPath -Recurse -Force
            Write-Host "   ✅ Data files removed"
        }
    }

    Write-Host ""
    Write-Host "✅ Uninstall complete" -ForegroundColor Green
    exit 0
}

# Install
Write-Host "📦 Installing Kemosabe TTS..." -ForegroundColor Green
Write-Host ""

# Create directories
Write-Host "📁 Creating directories..."
New-Item -ItemType Directory -Path $InstallPath -Force | Out-Null
New-Item -ItemType Directory -Path "$DataPath\models" -Force | Out-Null
New-Item -ItemType Directory -Path "$DataPath\assets" -Force | Out-Null
New-Item -ItemType Directory -Path "$DataPath\logs" -Force | Out-Null
Write-Host "   ✅ Directories created"

# Check if binary exists
$BinaryPath = "target\release\kemosabe-tts.exe"
if (-not (Test-Path $BinaryPath)) {
    Write-Host ""
    Write-Host "⚠️  Binary not found: $BinaryPath" -ForegroundColor Yellow
    Write-Host "   Building from source..." -ForegroundColor Yellow
    cargo build --release
    if (-not (Test-Path $BinaryPath)) {
        Write-Host "❌ Build failed" -ForegroundColor Red
        exit 1
    }
}

# Copy binary
Write-Host "📋 Copying service binary..."
Copy-Item -Path $BinaryPath -Destination "$InstallPath\kemosabe-tts.exe" -Force
Write-Host "   ✅ Binary installed"

# Copy CLI
$CLIPath = "target\release\kemosabe-cli.exe"
if (Test-Path $CLIPath) {
    Copy-Item -Path $CLIPath -Destination "$InstallPath\kemosabe-cli.exe" -Force
    # Add to PATH
    $envPath = [Environment]::GetEnvironmentVariable("Path", "Machine")
    if ($envPath -notlike "*$InstallPath*") {
        [Environment]::SetEnvironmentVariable("Path", "$envPath;$InstallPath", "Machine")
        Write-Host "   ✅ CLI installed and added to PATH"
    } else {
        Write-Host "   ✅ CLI installed"
    }
}

# Copy config
Write-Host "📝 Creating configuration..."
if (-not (Test-Path "$DataPath\tts-config.json")) {
    Copy-Item -Path "tts-config.json" -Destination "$DataPath\tts-config.json" -Force -ErrorAction SilentlyContinue
}
Write-Host "   ✅ Configuration created"

# Copy offerings manifest
Copy-Item -Path "offerings.json" -Destination "$DataPath\offerings.json" -Force -ErrorAction SilentlyContinue

# Python setup
if (-not $SkipPython) {
    Write-Host ""
    Write-Host "🐍 Setting up Python environment..."

    # Check Python
    $pythonVersion = python --version 2>&1
    if ($pythonVersion -match "Python 3.1[1-9]") {
        Write-Host "   ✅ Python found: $pythonVersion"
    } else {
        Write-Host "   ⚠️  Python 3.11+ required" -ForegroundColor Yellow
        Write-Host "   Download from: https://www.python.org/downloads/" -ForegroundColor Yellow
    }

    # Install Python dependencies
    Write-Host "   Installing Python packages..."
    pip install -r python\requirements.txt --quiet
    Write-Host "   ✅ Python environment ready"
}

# Models
if (-not $SkipModels) {
    Write-Host ""
    Write-Host "📚 Voice models..."
    Write-Host "   Models should be downloaded separately (see models/README.md)"
    Write-Host "   Run: ./models/download.sh" -ForegroundColor Yellow
}

# Register service
Write-Host ""
Write-Host "🔧 Registering Windows service..."

$serviceBinPath = "`"$InstallPath\kemosabe-tts.exe`""

# Remove existing service if present
$existingService = Get-Service -Name $ServiceName -ErrorAction SilentlyContinue
if ($existingService) {
    Stop-Service -Name $ServiceName -Force -ErrorAction SilentlyContinue
    sc.exe delete $ServiceName
    Start-Sleep -Seconds 2
}

# Create service
sc.exe create $ServiceName binPath= $serviceBinPath start= auto DisplayName= $DisplayName
sc.exe description $ServiceName "Kemosabe Text-to-Speech Service - Council of Voices. Built with Good Mind, Seven Generations."

if ($LASTEXITCODE -eq 0) {
    Write-Host "   ✅ Service registered"
} else {
    Write-Host "   ❌ Service registration failed" -ForegroundColor Red
    exit 1
}

# Start service
Write-Host ""
Write-Host "▶️  Starting service..."
Start-Service -Name $ServiceName -ErrorAction SilentlyContinue

Start-Sleep -Seconds 3

$service = Get-Service -Name $ServiceName
if ($service.Status -eq 'Running') {
    Write-Host "   ✅ Service running" -ForegroundColor Green
} else {
    Write-Host "   ⚠️  Service not started (check logs)" -ForegroundColor Yellow
    Write-Host "   Manual start: sc.exe start $ServiceName" -ForegroundColor Yellow
}

# Summary
Write-Host ""
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host "✅ Installation Complete!" -ForegroundColor Green
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host ""
Write-Host "📍 Installation Path: $InstallPath"
Write-Host "📍 Data Path: $DataPath"
Write-Host "📍 Config: $DataPath\tts-config.json"
Write-Host ""
Write-Host "🔍 Test the service:" -ForegroundColor Cyan
Write-Host "   kemosabe-cli health"
Write-Host "   kemosabe-cli status"
Write-Host "   kemosabe-cli voices"
Write-Host "   kemosabe-cli speak `"Hello from the Council`""
Write-Host ""
Write-Host "🌐 HTTP API: http://localhost:9877"
Write-Host "🔌 Named Pipe: \\.\pipe\KemosabeTTS"
Write-Host ""
Write-Host "📚 Documentation:"
Write-Host "   README.md - Overview and quick start"
Write-Host "   API.md - Complete API reference"
Write-Host "   VOICES.md - Voice identities"
Write-Host "   CEREMONY.md - Ceremonial protocol"
Write-Host ""
Write-Host "🌳 Built with Good Mind. Built for Seven Generations." -ForegroundColor Green
Write-Host ""
