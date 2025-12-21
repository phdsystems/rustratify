# Workspace Migration Script
# This script converts the monolithic rustratify crate into a workspace

Write-Host "Starting workspace migration..." -ForegroundColor Green

# Step 1: Create crates directory
Write-Host "`nStep 1: Creating crates directory..."
New-Item -ItemType Directory -Force -Path "crates" | Out-Null

# Step 2: Extract validation crate
Write-Host "`nStep 2: Extracting rustratify-validation..."
$validationDir = "crates/rustratify-validation"
New-Item -ItemType Directory -Force -Path "$validationDir/src" | Out-Null

# Copy validation files
Copy-Item -Recurse -Force "src/core/validation/*" "$validationDir/src/"

Write-Host "Migration script ready. Run step by step." -ForegroundColor Yellow
