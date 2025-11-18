# Installation Guide

Complete installation guide for Kemosabe TTS on Windows.

## Prerequisites

### Required

- **Windows 10/11** (64-bit)
- **4GB+ RAM** (8GB recommended)
- **2GB disk space** (for service + models)
- **Administrator privileges**

### Build from Source

- **Rust** 1.70+ ([rustup.rs](https://rustup.rs))
- **Python** 3.11+ ([python.org](https://www.python.org/downloads/))
- **Git** ([git-scm.com](https://git-scm.com))

## Quick Install (Windows Service)

### 1. Clone Repository

```powershell
git clone https://github.com/yourorg/CoM-TTS.git
cd CoM-TTS
```

### 2. Build Service

```powershell
cargo build --release
```

This will create:
- `target/release/kemosabe-tts.exe` - Service binary
- `target/release/kemosabe-cli.exe` - CLI tool

### 3. Download Voice Models

```bash
cd models
./download.sh
```

Or download manually (see `models/README.md`)

### 4. Install Python Dependencies

```powershell
cd python
pip install -r requirements.txt
```

### 5. Install as Windows Service

```powershell
# Run PowerShell as Administrator
cd installer
.\install.ps1
```

The installer will:
- Create installation directories
- Copy binaries to `C:\Program Files\Kemosabe\TTS\`
- Copy data to `C:\ProgramData\Kemosabe\`
- Register Windows service
- Start service automatically

### 6. Verify Installation

```powershell
# Check service status
kemosabe-cli health

# Test synthesis
kemosabe-cli speak "Hello from the Council"

# Check voices
kemosabe-cli voices
```

## Manual Installation

### 1. Create Directories

```powershell
New-Item -ItemType Directory -Path "C:\Program Files\Kemosabe\TTS" -Force
New-Item -ItemType Directory -Path "C:\ProgramData\Kemosabe\models" -Force
New-Item -ItemType Directory -Path "C:\ProgramData\Kemosabe\assets" -Force
New-Item -ItemType Directory -Path "C:\ProgramData\Kemosabe\logs" -Force
```

### 2. Copy Files

```powershell
# Service binary
Copy-Item target\release\kemosabe-tts.exe "C:\Program Files\Kemosabe\TTS\"

# CLI tool
Copy-Item target\release\kemosabe-cli.exe "C:\Program Files\Kemosabe\TTS\"

# Configuration
Copy-Item tts-config.json "C:\ProgramData\Kemosabe\"

# Offerings manifest
Copy-Item offerings.json "C:\ProgramData\Kemosabe\"

# Voice models (if downloaded)
Copy-Item models\voices\* "C:\ProgramData\Kemosabe\models\" -Recurse
```

### 3. Register Service

```powershell
sc.exe create KemosabeTTS binPath= "C:\Program Files\Kemosabe\TTS\kemosabe-tts.exe" start= auto
sc.exe description KemosabeTTS "Kemosabe TTS - Council of Voices"
sc.exe start KemosabeTTS
```

### 4. Add CLI to PATH

```powershell
$envPath = [Environment]::GetEnvironmentVariable("Path", "Machine")
[Environment]::SetEnvironmentVariable("Path", "$envPath;C:\Program Files\Kemosabe\TTS", "Machine")
```

Restart PowerShell for PATH changes to take effect.

## Development Setup (Standalone Mode)

For development without Windows service:

### 1. Build

```bash
cargo build --release
```

### 2. Run Standalone

```bash
cargo run --release
```

Service will run in foreground, listening on:
- HTTP: `http://localhost:9877`
- Named Pipe: `\\.\pipe\KemosabeTTS`

### 3. Test with CLI

In another terminal:

```bash
cargo run --bin kemosabe-cli -- speak "Test message"
```

## Configuration

### Default Config Location

**Windows Service:** `C:\ProgramData\Kemosabe\tts-config.json`
**Standalone:** `./tts-config.json` (current directory)

### Sample Configuration

```json
{
  "service": {
    "pipe_name": "\\\\.\\pipe\\KemosabeTTS",
    "http_port": 9877,
    "http_enabled": true,
    "auto_start": true
  },
  "voices": {
    "Hiawatha": {
      "model": "C:\\ProgramData\\Kemosabe\\models\\melo-en-us-male-deep-q5_k_m",
      "speed": 0.9,
      "pitch": -2,
      "role": "Elder"
    }
  },
  "ceremony": {
    "require_headers": true
  }
}
```

### Disable Ceremony (Development Only)

```json
{
  "ceremony": {
    "require_headers": false
  }
}
```

## Troubleshooting

### Service won't start

**Check logs:**
```powershell
Get-Content "C:\ProgramData\Kemosabe\logs\kemosabe-tts.log"
```

**Check Windows Event Log:**
```powershell
Get-EventLog -LogName Application -Source KemosabeTTS -Newest 10
```

**Common issues:**
- Missing voice models
- Incorrect config paths
- Python not installed
- Port 9877 already in use

### Voice models not loading

1. Verify models exist:
   ```powershell
   ls "C:\ProgramData\Kemosabe\models\"
   ```

2. Check config paths match actual files

3. Download models if missing:
   ```bash
   cd models
   ./download.sh
   ```

### Python import errors

```powershell
# Reinstall dependencies
pip install -r python\requirements.txt --force-reinstall

# Verify Python version
python --version  # Should be 3.11+
```

### Port already in use

Change port in config:
```json
{
  "service": {
    "http_port": 9878
  }
}
```

Restart service:
```powershell
sc.exe stop KemosabeTTS
sc.exe start KemosabeTTS
```

### Named pipe connection fails

- Ensure service is running: `sc.exe query KemosabeTTS`
- Check pipe name in config matches client code
- Verify no other service using same pipe name

## Uninstallation

### Automated

```powershell
cd installer
.\install.ps1 -Uninstall
```

### Manual

```powershell
# Stop and remove service
sc.exe stop KemosabeTTS
sc.exe delete KemosabeTTS

# Remove files (optional)
Remove-Item "C:\Program Files\Kemosabe" -Recurse -Force
Remove-Item "C:\ProgramData\Kemosabe" -Recurse -Force
```

## Upgrading

### 1. Stop service

```powershell
sc.exe stop KemosabeTTS
```

### 2. Backup config

```powershell
Copy-Item "C:\ProgramData\Kemosabe\tts-config.json" "C:\ProgramData\Kemosabe\tts-config.json.backup"
```

### 3. Pull updates

```bash
git pull origin main
```

### 4. Rebuild

```powershell
cargo build --release
```

### 5. Copy new binary

```powershell
Copy-Item target\release\kemosabe-tts.exe "C:\Program Files\Kemosabe\TTS\" -Force
```

### 6. Restart service

```powershell
sc.exe start KemosabeTTS
```

## Performance Tuning

### CPU Optimization

In `python/melo_engine.py`:

```python
# Adjust thread count based on CPU cores
torch.set_num_threads(16)  # For 16-core CPU
```

### Memory Usage

- **Idle:** ~500 MB (6 voices loaded)
- **Active:** ~800 MB (during synthesis)
- **Peak:** ~1.2 GB (multiple concurrent requests)

To reduce memory:
- Reduce loaded voices
- Use Q4_K_M quantization instead of Q5_K_M

### Audio Buffer

In config:

```json
{
  "audio": {
    "buffer_size": 512  // Lower for less latency, higher for stability
  }
}
```

## Security

- **Localhost only** - Service binds to 127.0.0.1
- **No external access** - Firewall not needed (local IPC only)
- **Ceremony required** - 403 without proper headers
- **No telemetry** - Zero outbound connections
- **Logs local** - All data stays on machine

## Next Steps

After installation:

1. **Read documentation:**
   - [README.md](README.md) - Overview
   - [API.md](API.md) - API reference
   - [VOICES.md](VOICES.md) - Voice identities
   - [CEREMONY.md](CEREMONY.md) - Ceremonial protocol

2. **Test voices:**
   ```bash
   kemosabe-cli speak "Test Hiawatha" --voice Hiawatha
   kemosabe-cli speak "Test Milo" --voice Milo
   ```

3. **Integrate with your application:**
   - HTTP API: See `API.md`
   - Named Pipe: See `API.md` examples

4. **Configure ceremony:**
   - Set up proper headers in your client
   - Choose appropriate consent level

---

**Need help?** Check the documentation or contact: kemosabe@positivesymbiosis.com

**Built with Good Mind. Built for Seven Generations.** 🌳
