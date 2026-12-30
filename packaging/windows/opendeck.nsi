; Bộ cài đặt OpenDeck (Rust) trên Windows (NSIS Unicode, giao diện Tiếng Việt)
; Cài đặt theo người dùng (HKCU), không cần quyền Quản trị viên (Admin).
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "2.0.0"
!endif
!ifndef DIST_DIR
  !define DIST_DIR "..\..\target\release"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "..\..\dist\OpenDeck-Setup-win-x64.exe"
!endif
!ifndef ICON_FILE
  !define ICON_FILE "..\..\crates\app\assets\opendeck.ico"
!endif

Name "OpenDeck"
Caption "Cài đặt OpenDeck ${VERSION}"
UninstallCaption "Gỡ cài đặt OpenDeck"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\OpenDeck"
InstallDirRegKey HKCU "Software\OpenDeck" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "OpenDeck ${VERSION}"

; Biểu tượng bộ cài và trình gỡ cài đặt
!define MUI_ICON "${ICON_FILE}"
!define MUI_UNICON "${ICON_FILE}"
!define MUI_ABORTWARNING
!define MUI_ABORTWARNING_TEXT "Bạn có chắc muốn thoát khỏi trình cài đặt OpenDeck không?"

; Nội dung tiếng Việt cho từng trang cài đặt
!define MUI_WELCOMEPAGE_TITLE "Chào mừng đến với trình cài đặt OpenDeck"
!define MUI_WELCOMEPAGE_TEXT "Trình hướng dẫn này sẽ cài đặt OpenDeck ${VERSION} (Trình chiếu Slide HTML, Trợ lý AI, Đa ngôn ngữ, Video Studio & Cộng tác phòng) vào máy tính của bạn.$\r$\n$\r$\n• Cài đặt nhanh, không cần quyền Quản trị viên (Admin).$\r$\n• Tự động đăng ký mở tệp .hpdeck và .odkit.$\r$\n• Chạy mượt ngoại tuyến với dung lượng siêu gọn.$\r$\n$\r$\nNhấn Tiếp để bắt đầu."

!define MUI_DIRECTORYPAGE_TEXT_TOP "Chọn thư mục cài đặt OpenDeck. Bạn có thể giữ nguyên đường dẫn mặc định bên dưới hoặc nhấn Duyệt để chọn nơi khác."

!define MUI_FINISHPAGE_TITLE "Đã cài đặt hoàn tất OpenDeck!"
!define MUI_FINISHPAGE_TEXT "OpenDeck ${VERSION} đã sẵn sàng sử dụng. Bạn có thể mở ứng dụng ngay từ màn hình Desktop hoặc Start Menu."
!define MUI_FINISHPAGE_RUN "$INSTDIR\opendeck.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Khởi chạy OpenDeck ngay"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Vietnamese"

; Thông tin phiên bản hiển thị trong Properties của file Setup
VIProductVersion "2.0.0.0"
VIAddVersionKey /LANG=${LANG_VIETNAMESE} "ProductName" "OpenDeck"
VIAddVersionKey /LANG=${LANG_VIETNAMESE} "FileDescription" "Bộ cài đặt OpenDeck - Trình chiếu Slide HTML & AI Studio"
VIAddVersionKey /LANG=${LANG_VIETNAMESE} "CompanyName" "OpenDeck"
VIAddVersionKey /LANG=${LANG_VIETNAMESE} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_VIETNAMESE} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_VIETNAMESE} "LegalCopyright" "OpenDeck"

Section "OpenDeck" SecMain
  DetailPrint "Đang sao chép tệp chương trình OpenDeck..."
  SetOutPath "$INSTDIR"
  File "${DIST_DIR}\opendeck.exe"
  File "${DIST_DIR}\opendeck-relay.exe"
  File "register-file-assoc.ps1"

  WriteRegStr HKCU "Software\OpenDeck" "InstallDir" "$INSTDIR"

  DetailPrint "Đang tạo lối tắt trên Start Menu và Desktop..."
  CreateDirectory "$SMPROGRAMS\OpenDeck"
  CreateShortcut "$SMPROGRAMS\OpenDeck\OpenDeck.lnk" "$INSTDIR\opendeck.exe" "" "$INSTDIR\opendeck.exe" 0
  CreateShortcut "$SMPROGRAMS\OpenDeck\Gỡ cài đặt OpenDeck.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
  CreateShortcut "$DESKTOP\OpenDeck.lnk" "$INSTDIR\opendeck.exe" "" "$INSTDIR\opendeck.exe" 0

  DetailPrint "Đang đăng ký thông tin gỡ cài đặt..."
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "DisplayName" "OpenDeck"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "Publisher" "OpenDeck"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "DisplayIcon" "$INSTDIR\opendeck.exe,0"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck" "NoRepair" 1

  DetailPrint "Đang đăng ký mở tệp .hpdeck và .odkit..."
  WriteRegStr HKCU "Software\Classes\.hpdeck" "" "OpenDeck.DeckPackage"
  WriteRegStr HKCU "Software\Classes\OpenDeck.DeckPackage" "" "Gói trình chiếu OpenDeck"
  WriteRegStr HKCU "Software\Classes\OpenDeck.DeckPackage\DefaultIcon" "" "$INSTDIR\opendeck.exe,0"
  WriteRegStr HKCU "Software\Classes\OpenDeck.DeckPackage\shell\open\command" "" '"$INSTDIR\opendeck.exe" "%1"'

  WriteRegStr HKCU "Software\Classes\.odkit" "" "OpenDeck.BrandKit"
  WriteRegStr HKCU "Software\Classes\OpenDeck.BrandKit" "" "Bộ nhận diện thương hiệu OpenDeck"
  WriteRegStr HKCU "Software\Classes\OpenDeck.BrandKit\DefaultIcon" "" "$INSTDIR\opendeck.exe,0"
  WriteRegStr HKCU "Software\Classes\OpenDeck.BrandKit\shell\open\command" "" '"$INSTDIR\opendeck.exe" "%1"'

  ; Báo Windows Explorer cập nhật ngay biểu tượng & liên kết tệp
  System::Call 'Shell32::SHChangeNotify(i 0x8000000, i 0, i 0, i 0)'

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  DetailPrint "Hoàn tất cài đặt OpenDeck ${VERSION}."
SectionEnd

Section "Uninstall"
  DetailPrint "Đang xoá các tệp chương trình OpenDeck..."
  Delete "$INSTDIR\opendeck.exe"
  Delete "$INSTDIR\opendeck-relay.exe"
  Delete "$INSTDIR\register-file-assoc.ps1"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DetailPrint "Đang xoá lối tắt và liên kết tệp..."
  Delete "$DESKTOP\OpenDeck.lnk"
  Delete "$SMPROGRAMS\OpenDeck\OpenDeck.lnk"
  Delete "$SMPROGRAMS\OpenDeck\Gỡ cài đặt OpenDeck.lnk"
  RMDir "$SMPROGRAMS\OpenDeck"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenDeck"
  DeleteRegKey HKCU "Software\OpenDeck"
  DeleteRegKey HKCU "Software\Classes\.hpdeck"
  DeleteRegKey HKCU "Software\Classes\OpenDeck.DeckPackage"
  DeleteRegKey HKCU "Software\Classes\.odkit"
  DeleteRegKey HKCU "Software\Classes\OpenDeck.BrandKit"

  System::Call 'Shell32::SHChangeNotify(i 0x8000000, i 0, i 0, i 0)'
  DetailPrint "Đã gỡ cài đặt OpenDeck khỏi máy tính."
SectionEnd
