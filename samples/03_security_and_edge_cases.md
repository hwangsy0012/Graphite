# 보안 정제 및 엣지 케이스 테스트

이 파일은 악성 HTML/XSS 페이로드가 포함된 `.md` 문서를 열었을 때 Graphite가 안전하게 무력화하는지 검증합니다.

## 1. XSS 차단 검증

<script>alert("XSS-SCRIPT-MUST-BE-STRIPPED")</script>

<img src="x" onerror="alert('XSS-IMG-ERROR')">

[악성 자바스크립트 링크](javascript:alert('XSS-JS-LINK'))

<a href="data:text/html,<script>alert(1)</script>">위험한 data 링크</a>

<iframe src="https://evil.example/embed"></iframe>

<div onclick="alert('XSS-ONCLICK')">일반 텍스트만 안전하게 남아야 합니다.</div>

<input type="text" value="spoofed">

## 2. 코드 블록 내 리터럴 pagebreak 보존

```markdown
<!-- pagebreak -->
<script>console.log('literal code block')</script>
```

## 3. 중첩 목록 및 이모지·한글 혼합

- 1단계 항목
  - 2단계 항목 (한글과 English 혼합)
    - 3단계 항목: ~~취소선~~ · **굵게** · *기울임* · `인라인 코드`
- [x] 완료된 보안 점검
- [ ] 추가 사용자 피드백

## 4. 없는 로컬 이미지 (깨지지 않고 안전 처리)

![존재하지 않는 이미지](./assets/does_not_exist.png)
