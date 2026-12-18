<p align="center"><img src="docs/icons/icon.png" width="96" alt="Desktop Companions 로고: 모니터 위에 누워 있는 주황색 픽셀 고양이"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>작업 표시줄과 창의 위쪽 가장자리에서 사는 Windows용 작은 픽셀 동물들.</b><br>
Rust로 작성했습니다. 작은 exe 두 개, 런타임 없음, 계정 없음, 설정할 것도 없습니다.</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="라이선스: Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="단색 배경 위의 액세서리를 착용한 픽셀 동물 여덟 마리: 실크해트를 쓴 오리, 파티 모자와 안경을 쓴 펭귄, 왕관을 쓴 개구리, 선글라스를 낀 고양이, Claude, 캡을 쓴 게가 작업 표시줄 위를 걷고, 후광이 있는 외계인과 마법사 모자를 쓴 슬라임이 어두운 창 위에 서 있습니다"></p>

<div align="center">

### 다운로드

**[최신 릴리스의 DesktopCompanions-Setup.exe](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · 사용자별 설치, 관리자 권한 불필요

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2.5 MB</h3>전용 메모리<br><sub>컴패니언 한 마리가 돌아다닐 때</sub></td>
    <td align="center" width="25%"><h3>~0.5 %</h3>CPU 코어 하나 기준<br><sub>한 마리가 걸을 때, 50마리는 3.7 %</sub></td>
    <td align="center" width="25%"><h3>1</h3>스레드<br><sub>동물 프로세스에 GPU도 UI 프레임워크도 없음</sub></td>
    <td align="center" width="25%"><h3>0</h3>계정 또는 추적<br><sub>설정과 저장 데이터는 내 PC에만 남음</sub></td>
  </tr>
</table>

## Desktop Companions를 사용하는 이유

- **이미 쓰고 있는 바탕 화면을 그대로 씁니다.** 동물들이 작업 표시줄과 열린 창의 위쪽 가장자리를 걷고,
  옆면을 기어오르고, 천장에 매달리고, 창을 옮기면 떨어집니다.
- **작게 유지됩니다.** 컴패니언 한 마리가 걸을 때 전용 메모리 약 2.5 MB와 코어 하나의 0.5 % 정도가
  필요합니다. 아무것도 움직이지 않으면 아무것도 그리지 않습니다. 수치는 [성능](#성능)에 있습니다.
- **입력 내용을 보지 않습니다.** 타이핑에 반응할 때는 Windows에서 마지막 입력 시각만 가져옵니다.
  키보드 후크는 없습니다. [개인정보 보호](#개인정보-보호)를 참고하세요.
- **모두 끌 수 있습니다.** 발자국부터 커서 훔치기까지, 모든 동작에 설정의 개별 스위치가 있습니다.

## 기능

<p align="center"><img src="docs/animations/walk.gif" alt="애니메이션: 오리, 고양이, 게, 개구리, 펭귄, 슬라임, 외계인, Claude가 어두운 막대 위를 왼쪽에서 오른쪽으로 걷습니다"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="후광이 있는 외계인과 마법사 모자를 쓴 슬라임이 어두운 창의 위쪽 가장자리에 서 있고, 뒤에 발자국과 슬라임 자국이 있습니다"><br><b>창 가장자리</b><br>보이는 창의 위쪽 가장자리는 모두 바닥이 됩니다. 가려진 부분은 제외됩니다.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="작업 표시줄 위의 선글라스와 스카프를 한 고양이, 파란 캡을 쓴 게, 픽셀 선글라스를 낀 Claude. 게와 Claude 위에 작은 하트"><br><b>액세서리</b><br>모자, 안경 등 16종. 모두 어떤 동물에게나 맞고, 각각 앞면, 옆면, 뒷면 모습이 있습니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="오리가 작업 표시줄 위를 왼쪽으로 걷고, 파티 모자를 쓴 펭귄이 빨간 공 옆에 서 있습니다. 뒤쪽 가장자리를 따라 회색 발자국"><br><b>발자국</b><br>동물마다 고유한 발자국과 파티클을 남깁니다. 몇 초 뒤에 사라집니다.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="컴패니언의 오른쪽 클릭 메뉴: 쓰다듬기, 먹이 주기, 액세서리, 집중 모드 시작, 음소거 해제, 이 컴패니언 제거, 설정, 종료"><br><b>오른쪽 클릭 메뉴</b><br>컴패니언 한 마리씩 쓰다듬고, 먹이를 주고, 꾸미고, 제거할 수 있습니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="레트로 8비트 스타일의 설정 창, 펫 탭: 동물 카드 여덟 장과 동물별 1에서 5까지의 수"><br><b>팀 구성하기</b><br>동물과 각각의 수를 고릅니다.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="설정, 오리의 옷장 탭: 희귀도별 색 테두리의 액세서리 16개, 실크해트와 나비넥타이는 착용 중으로 표시, 외알 안경, 배낭, 무지개 오라는 잠김"><br><b>옷장</b><br>컴패니언마다 꾸밉니다. 테두리 색은 희귀도를 나타내고, 잠긴 아이템은 선물에서 나옵니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="설정, 동작 탭: 이동, 기분, 마우스, 혼돈의 켜기와 끄기 스위치"><br><b>동작</b><br>동작마다 스위치 하나: 이동, 기분, 마우스, 혼돈.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="여덟 마리 동물을 앞에서 본 모습으로 한 줄에 나열한 그림. 아무것도 쓰지 않은 모습과 실크해트와 안경을 쓴 모습"><br><b>동물 아홉 종</b><br>외계인, 오리, 게, Claude, 고양이, Garfield, 개구리, 펭귄, 슬라임. 이 프로젝트를 위해 그린 32x32 픽셀 아트입니다.</td>
  </tr>
</table>

## 전체 기능

**동물**

- 동물 아홉 종: 외계인, 오리, 게, Claude, 고양이, Garfield (실제 치즈 태비 고양이를 모델로 한 통통한 고양이), 개구리, 펭귄, 슬라임. 직접 그린 32x32 픽셀 아트이며,
  픽셀이 선명하게 유지되도록 정수 배율로 확대됩니다. 각각 애니메이션 17개, 앞면, 옆면, 뒷면 보기를 지원합니다.
- 색상 변형: 동물마다 6가지 (고양이는 7가지, Garfield는 고정된 모습 하나뿐). 새 컴패니언마다 무작위로 하나가 정해지고, 옷장에서 컴패니언별로 바꿀 수 있습니다. 또한 컴패니언마다 색조가 조금씩 다릅니다 (끌 수 있음).
- 최대 100마리의 컴패니언을 동시에, 원하는 조합으로 사용할 수 있습니다. 서로를 알아보고 모입니다.
- 크기는 설정에서 바꿀 수 있습니다.

**이동** (각각 끌 수 있음)

- 작업 표시줄과 창의 위쪽 가장자리를 걷고, 그곳에 앉거나 잠을 잡니다.
- 창과 화면의 가장자리를 기어오르고, 천장을 따라 걷습니다.
- 중력: 창이 옮겨지거나, 최소화되거나, 닫힐 때, 그리고 던져진 뒤에 떨어집니다.
- 여러 모니터를 지원합니다. DPI가 섞여 있거나, 좌표가 음수이거나, 모니터를 꽂고 뺄 때도 마찬가지입니다.
- 전체 화면 게임이나 동영상이 실행되는 동안에는 숨습니다.
- 닿는 높이의 창 윗변으로 점프합니다. 고양이, 개구리, 외계인이 가장 잘 뛰고, 가필드는 거의 안
  뛰며, 오리와 펭귄은 낮은 가장자리에만 퍼덕여 오릅니다. 슬라임은 모든 화면 가장자리를 기어오르고
  천장을 거꾸로 지나가며, 고양이와 게는 창 옆면을 오르고, 오리와 펭귄은 오르지 않습니다.

**동작** (각각 끌 수 있음)

- 타이핑하면 반응하고, 자리를 비우면 잠듭니다.
- 스스로 놉니다: 놀기, 장난감으로 놀기, 또는 나를 등지고 가장자리에 앉아 화면 보기.
- 마우스 커서를 쫓아갑니다.
- 장난감을 빼앗으면 토라집니다.
- 성격: 동물마다 기질이 다릅니다. 고양이는 커서를 자주 훔치고 많이 자며, 가필드는 가장 많이 자고
  가장 많이 먹고, 오리는 다른 동물을 따라다니고, 펭귄은 껴안기를 좋아하고, Claude는 책을 많이
  읽고 커서를 절대 훔치지 않으며, 슬라임은 벽에 오래 붙어 있습니다. 끄면 모두 똑같이 행동합니다.
- 자리를 비울 때만이 아니라 가끔 낮잠을 잡니다. 고양이가 가장 많이, 가필드는 그보다 더 많이 잡니다.
  클릭하면 깹니다.
- 동물별 행동: 고양이는 그루밍과 꾹꾹이를 하고 창 가장자리에서 장식을 떨어뜨리며, 가필드는 종이
  상자에 들어가 배를 보이며 구릅니다. 오리는 줄지어 걷고 웅덩이에서 첨벙거리며, 펭귄은 배로
  미끄러지고, 개구리는 뛰어다니며 파리를 잡고, 게는 모래에 파묻히고 조개껍데기를 들고 다닙니다.
  외계인은 순간이동하고 견인 광선으로 메모를 끌어가며, Claude는 생각에 잠기고, 슬라임은
  천장에서 방울을 떨어뜨리고 메모지를 먹습니다.

**마우스** (각각 끌 수 있음)

- 컴패니언을 클릭하면 쓰다듬습니다. 마우스를 올리기만 해서는 아무 일도 일어나지 않습니다.
- 오른쪽 클릭 메뉴에서 먹이를 줍니다 (먹이는 상점에서 구합니다).
- 집어 들어서 던질 수 있습니다.
- 너무 자주 클릭하면 짜증을 내고 (2초에 3번), 그다음 뭅니다 (2초에 5번, 조절 가능).
  잠깐 커서를 훔치기도 합니다.
- 모든 컴패니언에 오른쪽 클릭 메뉴가 있습니다.

**혼돈** (각각 끌 수 있음)

- 사라지는 발자국과 파티클. 동물마다 다릅니다.
- 고른 폴더의 그림을 바탕 화면으로 가져옵니다.
- 문구가 적힌 스티커 메모를 가져옵니다. 직접 쓸 수도 있습니다.
- 다른 창을 조금 끌고 다닙니다. 기본값은 꺼짐입니다.
- Claude가 자체 픽셀 스타일의 무해한 가짜 오류 메시지를 가져옵니다. 클릭하면 닫힙니다.

**수집**

- 타이머로 받는 선물 (기본 60분마다). 희귀도는 일반부터 이국적까지 여섯 단계입니다.
- 중복된 것은 코인이 됩니다. 코인으로 상점에서 먹이, 장난감, 장식을 삽니다. 모두 로컬에만 있고
  거래할 수 없습니다.
- 액세서리 16종, 그리고 먹이, 장난감, 장식 (스노우볼, 화분, 용암 램프 등). 컴패니언들이 가지고 놉니다.
- 로컬 업적 15개.

**소리와 집중**

- 동물별 소리, 볼륨, 음소거.
- 타이머가 있는 집중 모드: 컴패니언이 얌전히 앉아 있고, 장난, 소리, 커서 쫓기가 없습니다.
- 알람과 반복 알림.

**제어**

- 메뉴가 있는 트레이 아이콘, Windows 시작 시 자동 실행 (선택), Esc를 길게 눌러 종료.
- 독일어와 영어를 전환할 수 있고, 모든 텍스트는 파일에 있습니다.
- Mods: 직접 만든 동물, 액세서리, 아이템, 업적, 텍스트. [Mods](#mods)를 참고하세요.
- 서명된 자동 업데이트(끌 수 있음). [개인정보 보호](#개인정보-보호)를 참고하세요.

## 조작

| 동작 | 결과 |
|---|---|
| 컴패니언 왼쪽 클릭 | 쓰다듬기. 빠르게 여러 번 클릭하면 짜증을 냅니다. |
| 컴패니언 드래그 | 집어 듭니다. 움직이는 중에 놓으면 던집니다. |
| 컴패니언 오른쪽 클릭 | 메뉴: 쓰다듬기, 먹이 주기, 액세서리, 집중 모드, 음소거, 이 컴패니언 제거, 설정, 종료 |
| 트레이 아이콘 오른쪽 클릭 | 메뉴: 컴패니언 추가, 컴패니언 제거, 일시 중지, 집중 모드, 음소거, 설정, 종료 |
| 트레이 아이콘 더블 클릭 | 설정 열기 |
| Esc 길게 누르기 (기본 2초) | 종료합니다. 시간은 바꿀 수 있고, 0으로 하면 꺼집니다. |

## 설정

`companions-settings.exe`는 트레이 메뉴에서 엽니다. 별도의 프로세스이므로 창이 열려 있는 동안에만
메모리를 사용합니다. 변경 사항은 즉시 저장되고, 컴패니언은 다시 시작하지 않아도 반영합니다.

| 탭 | 내용 |
|---|---|
| 펫 | 동물과 각각의 수, 크기, 컴패니언별 약간의 색상 차이 |
| 옷장 | 컴패니언별 색상과 액세서리, 먹이, 장난감, 장식 상점 |
| 동작 | 이동, 기분, 마우스, 혼돈 스위치, 그림 폴더, 직접 쓴 스티커 메모 텍스트 |
| 집중 | 집중 타이머, 알람, 알림 |
| 소리 | 동물 소리, 볼륨 |
| 시스템 | Windows 시작 시 실행, 전체 화면에서 숨기기, 모든 모니터, Esc 시간, mod 폴더 |
| 업적 | 진행 상황 |

모든 파일은 `%APPDATA%\DesktopCompanions`에 있습니다:

| 파일 | 내용 |
|---|---|
| `config.toml` | 설정 |
| `save.toml` | 코인, 아이템, 업적, 통계 |
| `mods\` | Mods |
| `memes\` | 기본 그림 폴더 |

환경 변수 `DESKTOP_COMPANIONS_DIR`을 설정하면 다른 폴더를 사용할 수 있습니다. 예를 들어 휴대용 구성에 쓸 수 있습니다.

## Mods

Mods는 허용됩니다. mod 폴더에서 불러오며 프로그램 자체는 바꾸지 않습니다.

mod는 `%APPDATA%\DesktopCompanions\mods\` 안에 `mod.toml`이 있는 폴더입니다. 형식은
[crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml)의 기본 제공 정의와 같습니다:

- `[[animal]]`: 스프라이트 시트 (PNG, 32x32 프레임, 애니메이션당 한 줄), 액세서리, 소리, 발자국의 앵커 포인트.
- `[[animal.variant]]`: 동물의 색상 변형. 스프라이트 시트, 발자국, 파티클에 쓰이는 원래 색에서 새 색으로의 대응표. 이름은 `lang/*.toml`에 `variant.<animal>.<id>`로 넣습니다.
- `[[item]]`: 액세서리 (슬롯은 머리, 눈, 목, 몸), 먹이, 장난감, 장식. 희귀도와 가격 포함.
- `[[achievement]]`: 통계 하나와 기준값.
- `[animal.traits]`: 동물의 기질과 능력(가중치, 낮잠 길이, 점프 높이, 오르기, 고유 행동).
  범위를 벗어난 값은 제한됩니다.
- `lang/en.toml`과 `lang/de.toml`: 이름과 텍스트. `notes = [ ... ]` 목록으로 직접 쓴 스티커 메모를 추가할 수 있습니다.
  동작 탭의 텍스트 버튼이 이 파일을 만들어 줍니다.

기본 제공 항목과 ID가 같은 항목은 기본 제공 항목을 대체합니다. mod 안의 경로는 mod 폴더 기준 상대 경로입니다.
손상된 mod 파일은 건너뛰며, 나머지는 그대로 불러옵니다.

## 개인정보 보호

Desktop Companions에는 계정, 원격 측정, 광고가 없습니다. 설정, 저장 데이터, mods는 내 PC의 앱 폴더에만 남습니다.

**업데이트 확인:** 앱은 새 버전이 있는지 GitHub에 물어봅니다. 앱이 하는 유일한 네트워크 연결입니다.

- **언제:** 시작 60초 후, 그 뒤로 24시간마다.
- **어디로:** 확인은 `api.github.com`. 업데이트를 설치할 때는 다운로드를 위해 `github.com`과 GitHub 다운로드 서버(`*.githubusercontent.com`)에도 연결합니다.
- **보내는 내용:** User-Agent `desktop-companions/<버전>`만 보냅니다. 사용자 데이터, ID, 설정, 원격 측정은 보내지 않습니다. 다른 웹 요청과 마찬가지로 GitHub는 IP 주소를 봅니다. [GitHub 개인정보처리방침](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)을 참고하세요.
- **서명:** 모든 업데이트는 ed25519로 서명되어 있고 설치 전에 서명, SHA-256, 설치된 버전보다 높은 버전인지 검증합니다.
- **끄기:** Settings > System > Updates > "Check for updates" 끄기. 그러면 앱은 스스로 네트워크에 연결하지 않습니다. "Check now" 버튼을 누를 때만 GitHub에 물어봅니다.
- **로그:** 마지막 결과는 로컬의 `%LOCALAPPDATA%\DesktopCompanions\update.log`에 저장됩니다.

프로그램이 읽고 하는 일 (코드로 확인함):

- **타이핑:** `GetLastInputInfo`만 사용합니다. 마지막 키보드 또는 마우스 입력의 시각만 알려 주며, 어떤 키인지는 알 수 없습니다.
  키보드 후크는 없고 아무것도 기록되지 않습니다.
- **Esc로 종료:** `GetAsyncKeyState`는 Esc 키만 확인합니다.
- **마우스:** 커서 위치는 쓰다듬기, 드래그, 쫓아가기를 위해 읽습니다. 커서를 훔칠 때는 `SetCursorPos`로 움직입니다.
- **창:** 컴패니언이 설 수 있는 곳을 알기 위해 보이는 창의 위치와 크기를 읽습니다.
  창 제목은 읽지 않습니다. 다른 창을 움직이는 것은 "창 끌고 다니기"뿐이며, 기본값은 꺼짐입니다.
- **그림:** 내가 고른 폴더 (또는 `memes` 폴더)에서만 읽습니다.
- **Windows 시작 시 실행:** 켰을 때만 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`에 값을 쓰고,
  끄면 삭제합니다.

## 성능

릴리스 빌드, Windows 11, 2560x1440, 실행당 60초, 소리 음소거:

| | |
|---|---|
| 컴패니언 1마리 걷는 중 | 전용 메모리 **2.5 MB**, 코어 하나의 **0.49 %**, 스레드 1개 |
| 컴패니언 1마리 정지 | **2.4 MB**, **0.26 %** |
| 컴패니언 10마리 | **6.7 MB**, **2.66 %** |
| 컴패니언 50마리 | **8.8 MB**, **3.70 %** |
| 컴패니언 100마리 | **10.8 MB**, **8.65 %** |
| 설정 창 | 열려 있는 동안 약 54 MB, 닫으면 **0** (별도 프로세스) |
| `companions.exe` | **2.2 MB**, 스프라이트와 소리 내장 |

방식: 동물은 CPU로 그리는 Win32 레이어드 창이며, GPU 컨텍스트도 UI 프레임워크도 사용하지 않습니다.
변화가 없는 동안에는 다시 그리지 않고, 창 변화는 폴링 대신 이벤트 후크로 받으며, 한 프레임의 창 이동은 한 번에 묶어서 보내고,
쉬고 있는 컴패니언은 다음 애니메이션 프레임에서만 갱신합니다.

모든 수치와 측정 방법: [docs/benchmarks.md](docs/benchmarks.md) (영어).

## 설치

Windows 11 x64가 필요합니다. Windows 10 x64에서도 동작할 것으로 보이지만 테스트하지 않았습니다.

[Releases](https://github.com/MinecollYT/desktop-companions/releases) 페이지에서 `DesktopCompanions-Setup-<version>.exe`를 다운로드해 실행합니다. 관리자
권한 없이 사용자별로 `%LOCALAPPDATA%\Programs\Desktop Companions`에 설치됩니다(폴더는 바꿀 수
있습니다). 옵션: Windows 시작 시 실행, 바탕 화면 바로 가기. 업데이트는 자동으로 설치됩니다
([개인정보](#개인정보-보호) 참고).

제거하려면: Windows 설정 > 앱 > 설치된 앱 > Desktop Companions > 제거. 제거를 확인하지 않으면
설정과 저장 데이터는 남습니다.

설치 프로그램에는 아직 Authenticode 서명이 없어서 처음 다운로드할 때 SmartScreen이 경고합니다.
대신 [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself)에 설명된 대로 릴리스 서명을 확인하세요.

## 상태 및 알려진 제한 사항

- Windows 전용입니다.
- 발자국이 사라지는 시간, 걷는 속도, 선물 가중치 같은 값은 `config.toml`에만 있고 설정 창에는 없습니다.

## 소스에서 빌드

Windows, 안정 버전 Rust 툴체인, Windows SDK가 포함된 MSVC Build Tools가 필요합니다.
개인 용도로 빌드하는 것은 괜찮습니다. 빌드나 수정한 버전을 다른 사람에게 전달하는 것은 허용되지 않습니다 ([라이선스](#라이선스) 참고).

```
cargo build --release
cargo test
```

exe는 `target\release\`에 생성됩니다. `DESKTOP_COMPANIONS_PROF=1`을 설정하면 단계별 시간 측정 데이터가 앱 폴더의
`prof.log`에 기록됩니다.

## 크레딧

[GPUI](https://www.gpui.rs/) (설정 창), [windows-rs](https://github.com/microsoft/windows-rs),
[png](https://github.com/image-rs/image-png), [image](https://github.com/image-rs/image),
[serde](https://serde.rs/), [toml](https://github.com/toml-rs/toml)을 기반으로 만들었습니다.

- 글꼴: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans)와
  [Silkscreen](https://github.com/googlefonts/silkscreen), SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts)).
- 소리: [Kenney](https://kenney.nl/)와 [Freesound](https://freesound.org/)의 CC0 샘플.
  모든 출처는 [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md)에 있습니다.
- 동물, 액세서리, 아이템: 이 프로젝트를 위해 그렸습니다.

## 라이선스

[Desktop Companions License 1.0](LICENSE). PolyForm Strict License 1.0.0을 바탕으로 했지만 PolyForm 라이선스는 아닙니다.
효력이 있는 것은 [LICENSE](LICENSE)의 영어 텍스트이며, 여기에 있는 것은 요약일 뿐입니다:

- **허용:** 어떤 목적으로든 사용 (직장과 회사에서의 사용 포함). 직접 만든 mods 불러오기.
- **허용되지 않음:** 판매하거나 어떤 대가든 요구하는 것 (묶음 상품이나 유료 장벽 뒤 포함). 수정하거나 이를 바탕으로 새 저작물을 만드는 것.
  어떤 형태로든 전달하는 것 (무료이거나 회사 내부인 경우 포함). 누구나 이 GitHub 페이지에서 다운로드합니다. 링크를 공유하는 것은 괜찮습니다.

글꼴은 SIL Open Font License 1.1, 소리는 CC0 라이선스를 그대로 유지합니다.

## AI 면책 조항

Desktop Companions는 Claude로 만들었지만 평범한 사람이 테스트했습니다 :)
