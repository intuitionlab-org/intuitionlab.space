//! 示例页：Charming + ECharts
//! 服务端用 charming 生成 option JSON，前端用 ECharts 渲染。

use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ChartsShowcase() -> Element {
    let option_json = use_loader(move || intuitionlab_api::get_demo_chart_option())?;

    rsx! {
        document::Script { src: "https://cdn.jsdelivr.net/npm/echarts@5/dist/echarts.min.js" }
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-8", "示例 · 图表" }
                h1 { class: "text-24 font-light text-ink mb-2", "Charming + ECharts 示例" }
                p { class: "text-14 text-ink-secondary mb-10 max-w-[480px]",
                    "服务端用 Rust charming 库生成 ECharts option，前端加载 ECharts 后 setOption 渲染。"
                }
                div { class: "flex gap-3 mb-10",
                    Link {
                        to: Route::ComponentsShowcase {},
                        class: "text-12 text-ink-tertiary hover:text-ink-secondary",
                        "组件"
                    }
                    Link {
                        to: Route::ChartsShowcase {},
                        class: "text-12 text-ink font-medium",
                        "图表"
                    }
                }

                script {
                    r#type: "application/json",
                    id: "chart-option-json",
                    dangerous_inner_html: option_json.read().clone(),
                }
                div {
                    id: "chart-demo",
                    style: "width: 100%; max-width: 640px; min-width: 320px; height: 360px; min-height: 360px; background: var(--surface-1);",
                }
                ChartInit {}
            }
        }
    }
}

/// 客户端执行：从 #chart-option-json 读取 option，或用 fetch 兜底，用 ECharts 初始化图表
#[component]
fn ChartInit() -> Element {
    use_effect(move || {
        #[cfg(feature = "web")]
        {
            dioxus::web::eval(
                r#"
(function() {
  function render(el, opt) {
    try {
      var old = window.echarts.getInstanceByDom(el);
      if (old) old.dispose();
      window.echarts.init(el).setOption(opt);
    } catch (e) { console.error('chart render', e); }
  }
  function init() {
    var el = document.getElementById('chart-demo');
    if (!el) { setTimeout(init, 100); return; }
    if (typeof window.echarts === 'undefined') { setTimeout(init, 100); return; }
    var opt = null;
    var optEl = document.getElementById('chart-option-json');
    if (optEl) {
      var txt = (optEl.textContent || optEl.innerText || '').trim();
      if (txt) try { opt = JSON.parse(txt); } catch (e) {}
    }
    if (!opt) {
      fetch('/api/examples/chart-option').then(function(r) { return r.text(); })
        .then(function(t) { try { return JSON.parse(t); } catch(e) { return null; } })
        .then(function(o) { if (o && el) render(el, o); });
      return;
    }
    render(el, opt);
  }
  if (document.readyState === 'complete') setTimeout(init, 150);
  else window.addEventListener('load', function() { setTimeout(init, 150); });
})();
"#,
            );
        }
    });
    rsx! {}
}
