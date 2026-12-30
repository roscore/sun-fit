![sun-fit 아파트 일조 시뮬레이션 화면 녹화](docs/demo.gif)

# sun-fit

우리 집 창에 직접 해가 드는 시간을 추정하는 한국어 중심의 정적 웹 앱입니다. 위치와 창 방향, 층수, 앞동 배치를 바꾸며 동지의 일조 조건을 비교할 수 있습니다.

**▶ 바로 써 보기: 저장소 오른쪽 About 링크**

**주의** · 간이 모형의 추정치입니다. 일조권 침해나 수인한도에 대한 법적 판단, 감정 또는 현장 측정을 대신할 수 없습니다.

## 사용법

1. 서울·부산·대전·광주·제주 중 하나를 고르거나 위도와 경도를 입력하세요. 모바일에서는 상단 **조건**을 누르세요.
2. 거주 층, 층고, 창의 너비·높이와 방위각을 설정하세요. 진북 0°에서 시계 방향이며 남향은 180°입니다.
3. 앞동을 최대 세 개 추가하세요. 거리는 창 중심에서 앞동의 가까운 벽 중앙까지 수평으로 잰 값입니다. 방위각 차는 창의 정면을 기준으로 시계 방향이 양수입니다. 앞동이나 번호를 끌어 옮길 수 있습니다.
4. 입체 화면의 빈 곳을 끌어 회전하고 휠이나 ± 버튼으로 확대·축소하세요. 평면은 북쪽이 위입니다. 태양 시점은 태양에서 건물 쪽을 바라봅니다. 지평선 부근과 밤에는 시점을 최소 2°로 유지합니다.
5. 재생하거나 시간 막대 또는 시간별 행을 선택하세요. 막대의 연한 노랑은 낮, 주황은 직사광 구간입니다. 입체 화면의 점선은 일출부터 일몰까지 방위와 고도를 천구에 투영한 궤적입니다. 창은 직사광이 들면 노란색입니다.
6. **A 고정**으로 현재 조건을 저장하고 값을 바꾸세요. 회색 건물은 이전 배치이며 표는 두 조건의 동지 결과를 비교합니다. **CSV**는 선택일의 분 단위 위치와 일조 상태를 내보냅니다.

**링크 공유**는 입력값과 A, 날짜 선택, 시각을 주소의 `#v1;` 조각에 저장하고 클립보드에 복사를 시도합니다. 링크를 받은 사람은 좌표를 포함한 입력값을 볼 수 있습니다. ‘오늘’은 링크를 열 때의 한국 날짜입니다. 서버 저장·위치 권한·외부 통신은 사용하지 않습니다. 브라우저는 같은 출처에서 앱 파일을 읽습니다.

## 판정과 계산

- **큰 판정은 항상 동지**입니다. 국가법령정보센터 손해배상(기) 판례(일련번호 69684)에서 참고한 두 조건 중 하나라도 충족하면 통과로 표시합니다. 09–15시 사이 최장 연속 120분 이상 **또는** 08–16시 사이 누적 240분 이상입니다. 두 시간대에 맞춰 구간을 각각 자릅니다.
- 두 조건 중 하나에서 기준보다 30분 이상 여유가 있으면 ‘해 잘 들어요’, 통과했지만 여유가 그보다 작으면 ‘아슬아슬’, 둘 다 미달하면 ‘해가 부족해요’입니다. 30분은 앱의 표시 규칙입니다.
- 층수 제안은 80층 이내에서 다시 계산합니다. 미달이면 처음 통과하는 층을, 통과 중이면 누적 30분 개선을 목표로 합니다. 목표에 못 미쳐도 가능한 최선의 증가분이 있으면 이를 표시합니다. 해당 층의 실재 여부는 확인하지 않습니다.
- **일조 분석은 선택한 날짜**를 따릅니다. 동지 12월 21일, 춘분 3월 21일, 하지 6월 21일은 대표일입니다. NOAA의 General Solar Position Calculations에 따라 365일 달력의 정오에 균시차와 적위를 계산합니다. 윤일은 3월 1일과 같은 일차로 놓습니다. 경도와 한국 표준시(KST, UTC+9)로 시각을 보정합니다. 일출·일몰은 고도 −0.833°이며 직사광은 태양 중심이 지평선 위에 있을 때만 셉니다.
- 1분마다 창을 가로세로 세 칸씩 나눠 각 칸 중심에서 태양을 향해 광선을 쏩니다. 창 앞쪽에서 9개 중 5개 이상이 막히지 않으면 직사광입니다. 구간은 시작 분을 포함하고 종료 분을 제외합니다. 시간별 원인은 매 정각의 지평선, 창 각도, 가장 많은 광선을 먼저 가린 앞동 번호 중 하나입니다.
- 위도 20–50°N, 경도 110–150°E의 평지와 수직 창을 가정합니다. 창 하단은 바닥에서 0.7m 이내로 정하고 층고에 맞춥니다. 모형의 우리 동은 너비 20m, 거주 층보다 한 층 높은 건물입니다. 모든 동의 깊이는 9m이며 앞동은 창을 마주 봅니다. 건물 간 겹침은 자동 보정하지 않습니다.
- 지형, 나무, 차양, 발코니, 날씨, 반사광, 실내 깊이와 실제 조도는 반영하지 않습니다. WebGL2가 없으면 평면과 거리별 단면을 함께 그립니다. 단면은 앞동의 각도를 펼친 개략도이며 판정에는 3차원 모형을 사용합니다.

## 빌드와 검증

Rust stable, wasm32-unknown-unknown 대상, rustfmt, Clippy, Trunk 0.22.2, wasm-bindgen CLI 0.2.131, Python 3(`python`), Git, Bash가 필요합니다. Windows에서 임시 폴더에 쓸 수 없다면 무시되는 `target/scratch`를 만들고 해당 빌드 프로세스의 TMP, TEMP, TMPDIR을 그 폴더로 지정하세요.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --all-targets -- -D warnings
trunk build --release --skip-version-check
bash tools/privacy_check.sh
```

`dist/`의 내용을 정적 호스트의 `/sun-fit/` 아래에 두고 WASM을 `application/wasm`으로 제공하세요. 앱에는 백엔드가 없습니다. `tools/release.py`는 배포 전 Rust 경로를 같은 길이로 치환합니다. 개인정보 검사는 Git의 추적 파일과 무시되지 않은 미추적 파일, 배포 파일을 검사합니다. 소스 트리의 바이너리는 메타데이터를 검사한 `docs/demo.gif`만 허용합니다. 푸시 시 검증은 항상 실행되고 Pages 단계는 저장소 변수 `ENABLE_PAGES`가 `true`일 때만 실행됩니다.

## English

**▶ Try it now: the repo About link.**

**Disclaimer** · This is an estimate for comparing apartments. It cannot establish legal rights, liability or compliance, and cannot replace an on-site assessment.

Choose a city or enter coordinates, adjust the apartment and window, then drag up to three facing buildings. Bearings run clockwise from true north. South is 180°. Orbit by dragging empty space, zoom with the wheel or buttons, and scrub or play the KST timeline. Yellow indicates direct sunlight. Pin A for a gray reference and winter comparison. The share fragment exposes the selected inputs, including coordinates, to anyone with the link. No backend, geolocation, telemetry or third-party runtime requests are used.

The headline always evaluates December 21. The case-law reference is at least 120 consecutive minutes within 09–15 **or** 240 total minutes within 08–16. Passing by less than 30 minutes on both measures gives the borderline label. Floor suggestions are re-simulated. The open panel and minute CSV follow the selected date.

The pure Rust model uses NOAA noon fractional-year declination and equation of time, longitude-corrected KST, representative dates and a 365-day calendar. Sunrise and sunset use −0.833°. Direct light requires positive altitude and five clear rays out of nine across a vertical window. The model assumes flat ground and rectangular buildings 9 m deep. It omits vegetation, balconies, weather, reflections and indoor illuminance. The WebGL2 scene uses web-sys. The fallback shows a plan and a schematic distance section.

Run the checks above and serve the release files from `/sun-fit/`. The workflow checks every push. Pages publishing is opt-in.

MIT · sun-fit contributors
