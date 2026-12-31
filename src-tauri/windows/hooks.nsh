; Client registration: mcp-clients.nsh (vendored fleet canonical) registers the stdio
; backend in detected AI tools when the user agrees. /NOMCP skips it.
!define MCP_REG_NAME "splatmaker-mcp"
!define MCP_REG_EXE "splatmaker-mcp-backend.exe"
!include "${__FILEDIR__}\mcp-clients.nsh"

; Kill UI + backend before install/uninstall (backend locks resources/*.exe).
!macro KillSplatmakerMcpFleetProcesses
  DetailPrint "Stopping splatmaker-mcp processes..."
  ExecWait 'taskkill /F /IM splatmaker-mcp-backend.exe /T' $0
  ExecWait 'taskkill /F /IM splatmaker-mcp-native.exe /T' $0
  !if "${INSTALLMODE}" == "currentUser"
    nsis_tauri_utils::KillProcessCurrentUser "splatmaker-mcp-backend.exe"
    Pop $0
    nsis_tauri_utils::KillProcessCurrentUser "splatmaker-mcp-native.exe"
    Pop $0
  !else
    nsis_tauri_utils::KillProcess "splatmaker-mcp-backend.exe"
    Pop $0
    nsis_tauri_utils::KillProcess "splatmaker-mcp-native.exe"
    Pop $0
  !endif
  Sleep 2000
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro KillSplatmakerMcpFleetProcesses
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro KillSplatmakerMcpFleetProcesses
  !insertmacro McpClientsUnregister
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro McpClientsRegister
!macroend
