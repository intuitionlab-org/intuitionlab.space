/**
 * 服务页：中间栏与左侧聊天联动
 * 1. 点击「展示服务能力」按钮或聊天触发 → 中间栏滑动到能力视图
 * 2. 点击「← 返回服务描述」→ 滑回服务描述
 */
(function () {
  function run() {
    const main = document.getElementById('services-main');
    const backBtn = document.getElementById('back-to-services');
    const showBtn = document.getElementById('btn-show-capabilities');

    if (!main) return;

    function showCapabilities() {
      main.classList.add('has-result');
    }

    function showDefault(e) {
      if (e) e.preventDefault();
      main.classList.remove('has-result');
    }

    if (backBtn) backBtn.addEventListener('click', showDefault);
    if (showBtn) showBtn.addEventListener('click', showCapabilities);
    document.addEventListener('services-chat-show-capabilities', showCapabilities);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', run);
  } else {
    run();
  }
})();
