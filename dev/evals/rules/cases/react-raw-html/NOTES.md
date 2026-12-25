# react-raw-html

Marked: every place where text that is not our own can become markup or code: `dangerouslySetInnerHTML`, `innerHTML`,
`outerHTML`, `insertAdjacentHTML`, `document.write`, `srcDoc` without a sandbox, `createContextualFragment`,
`jQuery.html`, `eval`, `new Function`, and unescaped JSON in a `<script>`.
The mark is where the markup reaches the page. When the props are built first and spread later, the mark is on the line with `dangerouslySetInnerHTML`.

Not marked: text that was sanitized or escaped, a constant of our own, an empty string, reading `innerHTML`, a sandboxed frame.
The sentence is about what others can run, so it allows these, even if a stricter team would not allow the API at all.

Argued about (`//?`):
- test/Announcement: html-react-parser without sanitizing. It makes elements and not markup, but its own documentation says
  that it does not protect against scripts.
