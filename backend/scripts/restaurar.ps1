# Restaura un respaldo en una base vacía y vuelve a aplicar los borrados (RS-05).
# Necesita: aws (AWS CLI), age, cargo y el PostgreSQL local. Las claves de R2 van en
# AWS_ACCESS_KEY_ID y AWS_SECRET_ACCESS_KEY (lectura de respaldos y de fotos).
param(
    [Parameter(Mandatory)][string]$Nombre,        # p. ej. diarios/parce-2026-12-26.dump.age
    [Parameter(Mandatory)][string]$ClavePrivada,  # archivo de age
    [Parameter(Mandatory)][string]$BaseDestino,   # base vacía, con el rol dueño
    [Parameter(Mandatory)][string]$CuentaR2,
    [string]$PgBin = 'D:\PostgreSQL\bin'
)
$ErrorActionPreference = 'Stop'

function Assert-Exito($paso) {
    if ($LASTEXITCODE -ne 0) { throw "Falló: $paso" }
}

$extremo = "https://$CuentaR2.r2.cloudflarestorage.com"
$env:AWS_DEFAULT_REGION = 'auto'
$env:AWS_REQUEST_CHECKSUM_CALCULATION = 'when_required'
$backend = Split-Path $PSScriptRoot -Parent
$compilado = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$temporal = Join-Path $env:TEMP "parce-restauracion-$([guid]::NewGuid())"
New-Item -ItemType Directory $temporal | Out-Null
try {
    # Antes de tocar DATABASE_URL: sqlx revisa las consultas contra la base de desarrollo.
    Push-Location $backend
    try {
        cargo build --quiet -p api --bin parce
        Assert-Exito 'compilar'
        $parce = (Resolve-Path (Join-Path $compilado 'debug\parce.exe')).Path
    } finally { Pop-Location }

    $cifrado = Join-Path $temporal 'respaldo.age'
    $copia = Join-Path $temporal 'respaldo.dump'
    aws s3 cp "s3://parce-flow-respaldos/$Nombre" $cifrado --endpoint-url $extremo
    Assert-Exito 'descargar'
    age --decrypt --identity $ClavePrivada --output $copia $cifrado
    Assert-Exito 'descifrar'
    & "$PgBin\pg_restore.exe" --no-owner --exit-on-error --dbname $BaseDestino $copia
    Assert-Exito 'restaurar'

    # Sin marcas, `ls` sale con 1 y no escribe nada.
    $marcas = aws s3 ls 's3://parce-flow-fotos/borrados/' --recursive --endpoint-url $extremo
    if ($LASTEXITCODE -ne 0 -and ($LASTEXITCODE -ne 1 -or $marcas)) { throw 'Falló: listar marcas' }
    $anterior = $env:DATABASE_URL
    $env:DATABASE_URL = $BaseDestino
    try {
        $marcas | & $parce borrados aplicar
        Assert-Exito 'aplicar borrados'
    } finally { $env:DATABASE_URL = $anterior }
} finally {
    Remove-Item -Recurse -Force $temporal
}
