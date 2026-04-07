/**
 * AI 聊天框 — 页面内嵌（无悬浮窗、无胶囊按钮、无拖拽），原型用
 * 依赖页面内已有的 #chat-box 及其 .chat-messages / .chat-input / .chat-send。
 * 输入需求 → 文字响应 + 其他影响。正式实现需接入 LLM 后端。
 */
(function () {
  const MOCK_RESPONSES = [
    '收到您的需求。这是一个原型演示，正式版本将接入 AI 后端，根据输入产生文字响应并可能触发其他操作（如创建任务、发送通知等）。',
    '需求已记录。在完整实现中，系统会解析意图、调用相应工具、返回结构化结果。',
    '理解。输入任意需求，输出文字 + 可选的副作用（如 API 调用、数据变更）。',
  ];

  function addMessage(container, role, text, effects) {
    const div = document.createElement('div');
    div.className = `chat-msg ${role}`;
    let html = '';
    if (role === 'ai') {
      html += '<div class="chat-msg-label">AI</div>';
    }
    html += `<div class="chat-msg-bubble">${escapeHtml(text)}</div>`;
    if (effects && effects.length) {
      html += `<div class="chat-effects"><span class="chat-effects-title">其他影响</span><div>${effects.map(e => escapeHtml(e)).join('<br>')}</div></div>`;
    }
    div.innerHTML = html;
    container.appendChild(div);
    container.scrollTop = container.scrollHeight;
  }

  function addTyping(container) {
    const div = document.createElement('div');
    div.className = 'chat-msg ai';
    div.innerHTML = '<div class="chat-msg-label">AI</div><div class="chat-msg-bubble"><div class="chat-typing"><span></span><span></span><span></span></div></div>';
    container.appendChild(div);
    container.scrollTop = container.scrollHeight;
    return div;
  }

  function escapeHtml(s) {
    const d = document.createElement('div');
    d.textContent = s;
    return d.innerHTML;
  }

  function mockRespond(input, container) {
    if (container && container.getAttribute('data-chat-context') === 'services') {
      const showCap = /服务能力|展示/.test(input);
      if (showCap) {
        document.dispatchEvent(new CustomEvent('services-chat-show-capabilities'));
        return { text: '好的，已在中间区域展示我们的服务能力。', effects: [] };
      }
    }
    const idx = Math.floor(Math.random() * MOCK_RESPONSES.length);
    const text = MOCK_RESPONSES[idx];
    const effects = [];
    if (input.includes('任务') || input.includes('创建')) {
      effects.push('已创建任务 #' + Math.floor(Math.random() * 9000 + 1000));
    }
    if (input.includes('邮件') || input.includes('联系')) {
      effects.push('已加入联系队列');
    }
    return { text, effects };
  }

  function init() {
    const container = document.getElementById('chat-box');
    if (!container) return;

    const messages = container.querySelector('.chat-messages');
    const input = container.querySelector('.chat-input');
    const sendBtn = container.querySelector('.chat-send');
    if (!messages || !input || !sendBtn) return;

    function send() {
      const text = input.value.trim();
      if (!text) return;

      addMessage(messages, 'user', text);
      input.value = '';
      input.style.height = 'auto';

      sendBtn.disabled = true;
      const typingEl = addTyping(messages);

      setTimeout(() => {
        typingEl.remove();
        const { text: resp, effects } = mockRespond(text, container);
        addMessage(messages, 'ai', resp, effects);
        sendBtn.disabled = false;
      }, 800 + Math.random() * 600);
    }

    sendBtn.addEventListener('click', send);

    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        send();
      }
    });

    input.addEventListener('input', function () {
      this.style.height = 'auto';
      this.style.height = Math.min(this.scrollHeight, 120) + 'px';
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
