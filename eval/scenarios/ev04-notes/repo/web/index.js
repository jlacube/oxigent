// The report page.
// TODO(owner): move the styles to a stylesheet.
export function render(report) {
  // NOTE(owner): escape the title before it reaches the page.
  return `<h1>${report.title}</h1>`;
}
