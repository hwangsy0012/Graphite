# A4 페이지 분할 스트레스 테스트 (Pagination Stress Test)

이 문서는 **대형 표 분할(`thead` 복제 유지)**, **긴 코드블록 분할**, **제목 고립(Orphan Heading) 방지**, **명시적 `<!-- pagebreak -->`**, 그리고 **장문 한국어/English 혼합 타이포그래피**를 한꺼번에 검증하기 위한 스트레스 테스트 샘플입니다.

## 1. 60행 데이터 테이블 분할 테스트

| 번호 | 항목 코드 | 모듈 이름 | 주요 검증 기준 | 상태 |
| :---: | :---: | :--- | :--- | :---: |
| 01 | GR-01 | `error.rs` | 한국어 에러 메시지 및 패닉 없는 전파 | 통과 |
| 02 | GR-02 | `theme.rs` | 6종 공유 테마 A4 물리 여백 범위 검증 | 통과 |
| 03 | GR-03 | `markdown.rs` | GFM 표·체크리스트·취소선·각주 파싱 | 통과 |
| 04 | GR-04 | `markdown.rs` | 코드블록 내부 pagebreak 지시어 무시 | 통과 |
| 05 | GR-05 | `markdown.rs` | XSS `<script>` 및 `onerror` 완전 차단 | 통과 |
| 06 | GR-06 | `file_io.rs` | UTF-8 BOM 및 Windows CRLF 줄바꿈 보존 | 통과 |
| 07 | GR-07 | `file_io.rs` | 비이미지 파일 확장자 asset 접근 차단 | 통과 |
| 08 | GR-08 | `state.rs` | 읽기 전용 기본 진입 및 중복 탭 방지 | 통과 |
| 09 | GR-09 | `state.rs` | 미저장 종료 시 디스크 원본 100% 불변 | 통과 |
| 10 | GR-10 | `state.rs` | 오클릭 방지 `is_dirty` 확인 가드 | 통과 |
| 11 | GR-11 | `state.rs` | 외부 `mtime` 변경 감지 및 `F5` 새로고침 | 통과 |
| 12 | GR-12 | `ipc.rs` | 타입 안전 IPC 명령어 및 유니코드 이스케이프 | 통과 |
| 13 | GR-13 | `styles.css` | 메모장·레이아웃 동일 타이포그래피 토큰 공유 | 통과 |
| 14 | GR-14 | `styles.css` | 다크 테마 인쇄 시 자동 백색 용지 변환 | 통과 |
| 15 | GR-15 | `app.js` | A4 210×297mm 정확한 시트 분할 측정 | 통과 |
| 16 | GR-16 | `app.js` | `Ctrl+Shift+휠/±` 및 `Ctrl+휠/±` 이중 단축키 | 통과 |
| 17 | GR-17 | `app.js` | 레이아웃 모드 종이 스케일 확대/축소 | 통과 |
| 18 | GR-18 | `app.js` | 메모장 모드 글꼴 확대 및 줄당 글자 수 감소 | 통과 |
| 19 | GR-19 | `app.js` | `Ctrl+F` 검색 하이라이트 및 카운터 | 통과 |
| 20 | GR-20 | `app.js` | `Ctrl+Shift+O` 목차 점프 및 강조 애니메이션 | 통과 |
| 21 | GR-21 | `perf-01` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 22 | GR-22 | `perf-02` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 23 | GR-23 | `perf-03` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 24 | GR-24 | `perf-04` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 25 | GR-25 | `perf-05` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 26 | GR-26 | `perf-06` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 27 | GR-27 | `perf-07` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 28 | GR-28 | `perf-08` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 29 | GR-29 | `perf-09` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 30 | GR-30 | `perf-10` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 31 | GR-31 | `perf-11` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 32 | GR-32 | `perf-12` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 33 | GR-33 | `perf-13` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 34 | GR-34 | `perf-14` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 35 | GR-35 | `perf-15` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 36 | GR-36 | `perf-16` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 37 | GR-37 | `perf-17` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 38 | GR-38 | `perf-18` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 39 | GR-39 | `perf-19` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 40 | GR-40 | `perf-20` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 41 | GR-41 | `perf-21` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 42 | GR-42 | `perf-22` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 43 | GR-43 | `perf-23` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 44 | GR-44 | `perf-24` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |
| 45 | GR-45 | `perf-25` | 장문 테이블 연속 행 분할 정합성 확인 | 검증중 |

<!-- pagebreak -->

## 2. 장문 코드 블록 분할 테스트

```rust
// Graphite Pagination Engine Stress Snippet
pub fn compute_layout_metrics(width_mm: f32, height_mm: f32, margin_mm: f32) -> (f32, f32) {
    let inner_w = width_mm - margin_mm * 2.0;
    let inner_h = height_mm - margin_mm * 2.0;
    (inner_w, inner_h)
}

fn line_01() { let _x = "A4 pagination stress test line 01 — 한글 테스트"; }
fn line_02() { let _x = "A4 pagination stress test line 02 — 한글 테스트"; }
fn line_03() { let _x = "A4 pagination stress test line 03 — 한글 테스트"; }
fn line_04() { let _x = "A4 pagination stress test line 04 — 한글 테스트"; }
fn line_05() { let _x = "A4 pagination stress test line 05 — 한글 테스트"; }
fn line_06() { let _x = "A4 pagination stress test line 06 — 한글 테스트"; }
fn line_07() { let _x = "A4 pagination stress test line 07 — 한글 테스트"; }
fn line_08() { let _x = "A4 pagination stress test line 08 — 한글 테스트"; }
fn line_09() { let _x = "A4 pagination stress test line 09 — 한글 테스트"; }
fn line_10() { let _x = "A4 pagination stress test line 10 — 한글 테스트"; }
fn line_11() { let _x = "A4 pagination stress test line 11 — 한글 테스트"; }
fn line_12() { let _x = "A4 pagination stress test line 12 — 한글 테스트"; }
fn line_13() { let _x = "A4 pagination stress test line 13 — 한글 테스트"; }
fn line_14() { let _x = "A4 pagination stress test line 14 — 한글 테스트"; }
fn line_15() { let _x = "A4 pagination stress test line 15 — 한글 테스트"; }
fn line_16() { let _x = "A4 pagination stress test line 16 — 한글 테스트"; }
fn line_17() { let _x = "A4 pagination stress test line 17 — 한글 테스트"; }
fn line_18() { let _x = "A4 pagination stress test line 18 — 한글 테스트"; }
fn line_19() { let _x = "A4 pagination stress test line 19 — 한글 테스트"; }
fn line_20() { let _x = "A4 pagination stress test line 20 — 한글 테스트"; }
fn line_21() { let _x = "A4 pagination stress test line 21 — 한글 테스트"; }
fn line_22() { let _x = "A4 pagination stress test line 22 — 한글 테스트"; }
fn line_23() { let _x = "A4 pagination stress test line 23 — 한글 테스트"; }
fn line_24() { let _x = "A4 pagination stress test line 24 — 한글 테스트"; }
fn line_25() { let _x = "A4 pagination stress test line 25 — 한글 테스트"; }
fn line_26() { let _x = "A4 pagination stress test line 26 — 한글 테스트"; }
fn line_27() { let _x = "A4 pagination stress test line 27 — 한글 테스트"; }
fn line_28() { let _x = "A4 pagination stress test line 28 — 한글 테스트"; }
fn line_29() { let _x = "A4 pagination stress test line 29 — 한글 테스트"; }
fn line_30() { let _x = "A4 pagination stress test line 30 — 한글 테스트"; }
fn line_31() { let _x = "A4 pagination stress test line 31 — 한글 테스트"; }
fn line_32() { let _x = "A4 pagination stress test line 32 — 한글 테스트"; }
fn line_33() { let _x = "A4 pagination stress test line 33 — 한글 테스트"; }
fn line_34() { let _x = "A4 pagination stress test line 34 — 한글 테스트"; }
fn line_35() { let _x = "A4 pagination stress test line 35 — 한글 테스트"; }
fn line_36() { let _x = "A4 pagination stress test line 36 — 한글 테스트"; }
fn line_37() { let _x = "A4 pagination stress test line 37 — 한글 테스트"; }
fn line_38() { let _x = "A4 pagination stress test line 38 — 한글 테스트"; }
fn line_39() { let _x = "A4 pagination stress test line 39 — 한글 테스트"; }
fn line_40() { let _x = "A4 pagination stress test line 40 — 한글 테스트"; }
fn line_41() { let _x = "A4 pagination stress test line 41 — 한글 테스트"; }
fn line_42() { let _x = "A4 pagination stress test line 42 — 한글 테스트"; }
fn line_43() { let _x = "A4 pagination stress test line 43 — 한글 테스트"; }
fn line_44() { let _x = "A4 pagination stress test line 44 — 한글 테스트"; }
fn line_45() { let _x = "A4 pagination stress test line 45 — 한글 테스트"; }
fn line_46() { let _x = "A4 pagination stress test line 46 — 한글 테스트"; }
fn line_47() { let _x = "A4 pagination stress test line 47 — 한글 테스트"; }
fn line_48() { let _x = "A4 pagination stress test line 48 — 한글 테스트"; }
fn line_49() { let _x = "A4 pagination stress test line 49 — 한글 테스트"; }
fn line_50() { let _x = "A4 pagination stress test line 50 — 한글 테스트"; }
```

<!-- pagebreak -->

## 3. 연속 문단 및 검색 테스트

이 문단은 `Ctrl + F` 검색 기능과 **메모장 모드 배율 변경 시 줄당 글자 수 감소 효과**를 확인하기 위해 작성되었습니다.  
핵심 키워드: **Graphite**, **모더니즘**, **Typography**, **A4 레이아웃**.

현대적인 문서 뷰어 소프트웨어는 단순한 텍스트 출력을 넘어 글의 호흡과 시각적 질서를 존중해야 합니다. 문장 너비(`ch`), 줄 간격(`line-height`), 자간(`letter-spacing`), 그리고 용지 여백은 모두 읽는 사람의 피로도를 낮추고 내용의 구조를 선명하게 드러내기 위해 설계된 물리적 장치입니다.

긴 URL 래핑 테스트: https://github.com/hwangsy0012/Graphite/releases/tag/v1.0.0/documentation/windows11/modernist-markdown-viewer-and-a4-print-studio
