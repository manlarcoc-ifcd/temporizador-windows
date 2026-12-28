$ErrorActionPreference = 'Stop'

function Invoke-Cargo {
    & cargo @args
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo termino con el codigo $LASTEXITCODE. El ejecutable anterior no se reemplazo."
    }
}

Push-Location -LiteralPath $PSScriptRoot
try {
    # Usamos la misma carpeta que la prueba de Windows para identificar el binario recien compilado.
    $target = Join-Path $PSScriptRoot 'target'
    Invoke-Cargo test --locked --target-dir $target
    Invoke-Cargo build --release --locked --target-dir $target

    $compilado = Join-Path $target 'release\temporizador.exe'
    $destino = Join-Path $PSScriptRoot 'temporizador.exe'
    $temporal = Join-Path $PSScriptRoot ("temporizador-{0}.tmp" -f [Guid]::NewGuid())
    try {
        # Copiamos primero a un archivo temporal en el mismo volumen. El reemplazo solo
        # se hace cuando la copia esta completa; un error no deja un ejecutable a medias.
        [IO.File]::Copy($compilado, $temporal, $false)
        if ([IO.File]::Exists($destino)) {
            [IO.File]::Replace($temporal, $destino, [NullString]::Value)
        } else {
            [IO.File]::Move($temporal, $destino)
        }
    } catch {
        throw "No se pudo actualizar $destino. Si el temporizador esta abierto, cierralo y vuelve a intentarlo. $($_.Exception.Message)"
    } finally {
        if ([IO.File]::Exists($temporal)) {
            [IO.File]::Delete($temporal)
        }
    }

    Write-Output "Ejecutable actualizado: $destino"
} finally {
    Pop-Location
}
