const React = window.React;
const ReactDOM = window.ReactDOM;
const html = window.htm.bind(React.createElement);

function App() {
  const [apiBase, setApiBase] = React.useState("http://127.0.0.1:8080");
  const [filter, setFilter] = React.useState("");
  const [items, setItems] = React.useState([]);
  const [loading, setLoading] = React.useState(false);
  const [error, setError] = React.useState("");

  const load = React.useCallback(async () => {
    setLoading(true);
    setError("");

    try {
      const res = await fetch(`${apiBase}/api/insights`);
      if (!res.ok) {
        throw new Error(`HTTP ${res.status}`);
      }
      const data = await res.json();
      setItems(Array.isArray(data) ? data : []);
    } catch (err) {
      console.error(err);
      setError(`请求失败：${err.message}`);
      setItems([]);
    } finally {
      setLoading(false);
    }
  }, [apiBase]);

  React.useEffect(() => {
    load();
  }, [load]);

  const visible = items.filter((item) =>
    !filter || item.title.toLowerCase().includes(filter.toLowerCase())
  );

  return html`
    <main className="page">
      <header className="hero">
        <p className="eyebrow">React Client Example</p>
        <h1>独立 React UI 示例</h1>
        <p className="intro">
          这个页面不嵌在 Dioxus 里，而是一个独立 React client。它直接请求同一套
          <code>/api/*</code> 合约，用来说明 UI 可以替换，而 backend 与 API 不变。
        </p>
      </header>

      <section className="panel">
        <div className="controls">
          <input
            value=${apiBase}
            onChange=${(e) => setApiBase(e.target.value)}
            placeholder="API Base，例如 http://127.0.0.1:8080"
          />
          <input
            value=${filter}
            onChange=${(e) => setFilter(e.target.value)}
            placeholder="按标题过滤…"
          />
          <button onClick=${load}>重新加载</button>
        </div>

        <p className="status">
          ${loading
            ? "正在请求 /api/insights ..."
            : `当前共 ${visible.length} 条结果`}
        </p>

        ${error ? html`<p className="error">${error}</p>` : null}

        <ul className="list">
          ${visible.map(
            (item) => html`
              <li key=${item.id} className="card">
                <p className="card-title">${item.title}</p>
                <div className="card-date">${item.date}</div>
              </li>
            `
          )}
        </ul>

        <p className="footer-note">
          说明：该示例直接消费当前 Dioxus fullstack 暴露的 HTTP 合约，而不是使用嵌入式 React。
        </p>
      </section>
    </main>
  `;
}

const root = ReactDOM.createRoot(document.getElementById("root"));
root.render(html`<${App} />`);
