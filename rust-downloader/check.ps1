
function Invoke-CargoCheck {
    param(
        [string]$Name,
        [string[]]$Arguments
    )

    Write-Host "`n--- $Name ---" -ForegroundColor Cyan

    & cargo @Arguments

    if ($LASTEXITCODE -ne 0) {
        Write-Host "`n$Name failed!" -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

Invoke-CargoCheck "Formatting" @("fmt", "--check")
Invoke-CargoCheck "Clippy" @("clippy", "--all-targets", "--", "-D", "warnings") 
Invoke-CargoCheck "Tests" @("test")
Invoke-CargoCheck "Compilation" @("check")

Write-Host "`nAll checks passed!" -ForegroundColor Green
