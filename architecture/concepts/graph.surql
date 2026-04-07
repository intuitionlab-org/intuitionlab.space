USE NS intuitionlab DB concepts;

DEFINE TABLE IF NOT EXISTS concept_node SCHEMALESS;
DEFINE TABLE IF NOT EXISTS concept_edge TYPE RELATION IN concept_node OUT concept_node SCHEMALESS;

CREATE ONLY concept_node:entry CONTENT {
  graph: "internet_exposure_governance",
  kind: "entry",
  title: "研究入口",
  summary: "某个终端所处位置与视角接触到的网络出口/入口",
  details: [
    "只是研究便利入口，不是产品概念",
    "分析视角不等于被描述实体本身",
    "允许从该入口向上回溯，不允许把它直接偷换成正式概念边界"
  ],
  views: ["overview", "catalog"],
  sort: 0
};

CREATE ONLY concept_node:grammar CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar",
  title: "结构语法",
  summary: "层 / 面 / 点 / 属性",
  details: [
    "还必须分开：领域类型 / 实例 / 属性名 / 属性值",
    "暴露先是点属性，再派生出暴露面"
  ],
  views: ["overview", "catalog"],
  sort: 1
};

CREATE ONLY concept_node:physical CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "物理层",
  point_name: "物理端口",
  summary: "外界通过哪些真实物理通道接到实体",
  native_faces: ["物理接入面"],
  derived_faces: ["物理启用面", "物理连通面", "物理暴露面"],
  boundaries: [
    "不回答 IP、路由、listener、URL、页面、API",
    "物理暴露端口 = 暴露=true 的物理端口"
  ],
  examples: ["有线端口", "无线端口", "蜂窝端口"],
  views: ["overview", "catalog"],
  sort: 10
};

CREATE ONLY concept_node:link CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "链路层",
  point_name: "链路接口",
  summary: "外界在二层里通过什么接口、成员域、邻接关系接到实体",
  native_faces: ["链路接入面"],
  derived_faces: ["链路启用面", "链路成域面", "链路暴露面"],
  boundaries: [
    "链路接口不是物理端口",
    "通过承载关系落在物理端口之上",
    "不回答三层身份和路由问题"
  ],
  examples: ["Ethernet 接口", "Wi-Fi station 接口", "bridge 成员接口", "VLAN 接口"],
  views: ["overview", "catalog"],
  sort: 20
};

CREATE ONLY concept_node:network CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "网络层",
  point_name: "网络节点",
  summary: "外界在三层里通过什么身份、路由可达性接到实体",
  native_faces: ["网络接入面"],
  derived_faces: ["网络配置面", "网络可达面", "网络暴露面"],
  boundaries: [
    "网络节点不是链路接口",
    "通过承载关系落在链路接口之上",
    "网络节点不是 IP 地址本身",
    "IP 地址 / 前缀是网络节点的重要属性之一"
  ],
  examples: ["IPv4 节点", "IPv6 节点", "VRF 内网络节点", "隧道网络节点"],
  views: ["overview", "catalog"],
  sort: 30
};

CREATE ONLY concept_node:transport CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "传输层",
  point_name: "传输端点",
  summary: "外界通过什么端点、保护机制、会话状态接到实体",
  native_faces: ["传输接入面"],
  derived_faces: ["传输监听面", "传输保护面", "传输会话面", "传输暴露面"],
  boundaries: [
    "传输端点不是网络节点",
    "通过承载关系落在网络节点之上",
    "传输端点不是端口号本身",
    "TLS / DTLS / QUIC-TLS 不单独升格成新的主层"
  ],
  examples: ["TCP 端点", "UDP 端点", "QUIC 端点", "SCTP 端点"],
  views: ["overview", "catalog"],
  sort: 40
};

CREATE ONLY concept_node:application CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "应用层",
  point_name: "应用实例",
  summary: "外界到底碰到什么协议入口、页面、API、动作",
  native_faces: ["应用协议接入面", "应用资源交互面"],
  derived_faces: ["应用协议暴露面", "应用资源可见面", "应用资源可交互面", "应用资源暴露面"],
  boundaries: [
    "不再单独拆服务层",
    "协议接入型应用实例不是传输端点",
    "资源交互型应用实例不是 URL/path/method 字符串本身"
  ],
  examples: ["HTTPS 实例", "HTTP/3 实例", "页面实例", "API 实例", "动作实例"],
  views: ["overview", "catalog"],
  sort: 50
};

CREATE ONLY concept_node:business CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "业务层",
  point_name: "业务能力",
  summary: "系统真实完成了什么业务效果",
  native_faces: ["业务能力面"],
  derived_faces: ["业务可触发面", "业务变更面", "业务暴露面"],
  boundaries: [
    "业务能力不是应用实例",
    "通过触发关系由资源交互型应用实例引发"
  ],
  examples: ["身份建立能力", "查询能力", "发布能力", "回滚能力"],
  views: ["overview", "catalog"],
  sort: 60
};

CREATE ONLY concept_node:interaction CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "交互层",
  point_name: "交互流程",
  summary: "多个业务能力如何被进入、确认、反馈、结束",
  native_faces: ["交互流程面"],
  derived_faces: ["交互可进入面", "交互确认面", "交互暴露面"],
  boundaries: [
    "交互流程不是业务能力",
    "通过编排关系组织业务能力"
  ],
  examples: ["登录流程", "浏览流程", "发布流程"],
  views: ["overview", "catalog"],
  sort: 70
};

CREATE ONLY concept_node:scenario CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "场景层",
  point_name: "场景",
  summary: "这些交互流程在什么真实情境、触发源、角色与约束下会一起成立",
  native_faces: ["场景面"],
  derived_faces: ["场景可落入面", "场景受限面", "场景暴露面"],
  boundaries: [
    "场景不是更大的交互流程",
    "场景通过采用关系组织交互流程"
  ],
  examples: ["新主体首次接入场景", "订单异常核查场景", "生产策略变更场景"],
  views: ["overview", "catalog"],
  sort: 80
};

CREATE ONLY concept_node:norm CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "规范层",
  point_name: "规范项",
  summary: "这个场景里必须怎样、不能怎样、允许什么例外",
  native_faces: ["规范面"],
  derived_faces: ["规范要求面", "规范禁止面", "规范暴露面"],
  boundaries: [
    "规范项不是场景",
    "规范项通过约束关系作用于场景"
  ],
  examples: ["接入准入规范", "异常核查规范", "生产变更规范"],
  views: ["overview", "catalog"],
  sort: 90
};

CREATE ONLY concept_node:governance CONTENT {
  graph: "internet_exposure_governance",
  kind: "layer",
  title: "治理层",
  point_name: "治理角色",
  summary: "谁有解释权、决定权、执行授权、监督权、纠偏权",
  native_faces: ["治理角色面"],
  derived_faces: ["治理裁决面", "治理纠偏面", "治理暴露面"],
  boundaries: [
    "治理角色不是规范项",
    "治理角色通过护持关系使规范可被稳定传导"
  ],
  examples: ["接入治理角色", "异常核查治理角色", "生产变更治理角色"],
  views: ["overview", "catalog"],
  sort: 100
};

CREATE ONLY concept_node:grammar_term_layer CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_term",
  title: "层",
  summary: "一种可以无限延展的同类事实平面",
  views: ["catalog"],
  sort: 1000
};

CREATE ONLY concept_node:grammar_term_face CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_term",
  title: "面",
  summary: "某一层里有边界的一块平面",
  views: ["catalog"],
  sort: 1010
};

CREATE ONLY concept_node:grammar_term_point CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_term",
  title: "点",
  summary: "面上一个可定位、可触达、可作用的具体位置",
  views: ["catalog"],
  sort: 1020
};

CREATE ONLY concept_node:grammar_term_attribute CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_term",
  title: "属性",
  summary: "附着在层、面、点上的描述项",
  views: ["catalog"],
  sort: 1030
};

CREATE ONLY concept_node:grammar_rule_face_component CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_rule",
  title: "面是层中的组成面",
  summary: "面是层中的组成面，不是层属性",
  views: ["catalog"],
  sort: 1040
};

CREATE ONLY concept_node:grammar_rule_point_component CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_rule",
  title: "点是面中的组成点",
  summary: "点是面中的组成点，不是面属性",
  views: ["catalog"],
  sort: 1050
};

CREATE ONLY concept_node:grammar_rule_instances_have_attributes CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_rule",
  title: "层面点都可拥有属性",
  summary: "层实例、面实例、点实例都可以拥有属性",
  views: ["catalog"],
  sort: 1060
};

CREATE ONLY concept_node:grammar_rule_exposure_derives_face CONTENT {
  graph: "internet_exposure_governance",
  kind: "grammar_rule",
  title: "暴露先是点属性",
  summary: "暴露先作为点属性出现，再派生出暴露面",
  views: ["catalog"],
  sort: 1070
};

CREATE ONLY concept_node:distinction_domain_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "distinction_term",
  title: "领域类型",
  summary: "领域中的类型名词，不等于某个具体实例",
  views: ["catalog"],
  sort: 1080
};

CREATE ONLY concept_node:distinction_instance CONTENT {
  graph: "internet_exposure_governance",
  kind: "distinction_term",
  title: "实例",
  summary: "某个可被指认、可被命名的具体对象",
  views: ["catalog"],
  sort: 1090
};

CREATE ONLY concept_node:distinction_attribute_name CONTENT {
  graph: "internet_exposure_governance",
  kind: "distinction_term",
  title: "属性名",
  summary: "描述项的名称，不等于具体的取值",
  views: ["catalog"],
  sort: 1100
};

CREATE ONLY concept_node:distinction_attribute_value CONTENT {
  graph: "internet_exposure_governance",
  kind: "distinction_term",
  title: "属性值",
  summary: "某个属性在具体实例上的实际取值",
  views: ["catalog"],
  sort: 1110
};

CREATE ONLY concept_node:app_subtype_protocol_entry CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_subtype",
  title: "协议接入型应用实例",
  summary: "能够完成真实应用协议握手或进入，并把外界带入某个应用资源空间的应用实例",
  views: ["catalog"],
  sort: 2000
};

CREATE ONLY concept_node:app_subtype_resource_interaction CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_subtype",
  title: "资源交互型应用实例",
  summary: "能够被外界看到、请求、调用或触发的页面、API、RPC、动作或查询型应用实例",
  views: ["catalog"],
  sort: 2010
};

CREATE ONLY concept_node:physical_attr_port_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "端口类型",
  summary: "物理端口的类型分类",
  views: ["catalog"],
  sort: 1200
};

CREATE ONLY concept_node:physical_attr_admin_state CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "管理状态",
  summary: "物理端口是否被管理上启用",
  views: ["catalog"],
  sort: 1210
};

CREATE ONLY concept_node:physical_attr_oper_state CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "运行状态",
  summary: "物理端口当前是否真实运行",
  views: ["catalog"],
  sort: 1220
};

CREATE ONLY concept_node:physical_attr_interface_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "接口类型",
  summary: "物理端口的接口形态",
  views: ["catalog"],
  sort: 1230
};

CREATE ONLY concept_node:physical_attr_medium CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "物理介质",
  summary: "物理端口所使用的实际传输介质",
  views: ["catalog"],
  sort: 1240
};

CREATE ONLY concept_node:physical_attr_link_rate CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "接口速率",
  summary: "物理端口当前宣告或协商出的链路速率",
  views: ["catalog"],
  sort: 1250
};

CREATE ONLY concept_node:physical_attr_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露",
  summary: "物理端口当前是否构成物理层暴露",
  views: ["catalog"],
  sort: 1260
};

CREATE ONLY concept_node:physical_attr_exposure_reason CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露原因",
  summary: "物理端口被判断为暴露的直接原因",
  views: ["catalog"],
  sort: 1270
};

CREATE ONLY concept_node:link_attr_link_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "链路类型",
  summary: "链路接口所采用的二层类型",
  views: ["catalog"],
  sort: 1300
};

CREATE ONLY concept_node:link_attr_link_identifier CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "链路标识",
  summary: "链路接口在二层中的标识",
  views: ["catalog"],
  sort: 1310
};

CREATE ONLY concept_node:link_attr_mode CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "工作模式",
  summary: "链路接口当前所在的二层工作模式",
  views: ["catalog"],
  sort: 1320
};

CREATE ONLY concept_node:link_attr_membership CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "成员",
  summary: "链路接口所处的成员域或二层组织",
  views: ["catalog"],
  sort: 1330
};

CREATE ONLY concept_node:link_attr_auth_state CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "认证状态",
  summary: "链路接口当前的认证或接入状态",
  views: ["catalog"],
  sort: 1340
};

CREATE ONLY concept_node:link_attr_oper_state CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "运行状态",
  summary: "链路接口当前是否真实运行",
  views: ["catalog"],
  sort: 1350
};

CREATE ONLY concept_node:link_attr_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露",
  summary: "链路接口当前是否构成链路层暴露",
  views: ["catalog"],
  sort: 1360
};

CREATE ONLY concept_node:link_attr_exposure_reason CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露原因",
  summary: "链路接口被判断为暴露的直接原因",
  views: ["catalog"],
  sort: 1370
};

CREATE ONLY concept_node:network_attr_network_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "网络类型",
  summary: "网络节点所属的三层类型",
  views: ["catalog"],
  sort: 1400
};

CREATE ONLY concept_node:network_attr_network_identifier CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "网络标识",
  summary: "网络节点在三层中的身份标识",
  views: ["catalog"],
  sort: 1410
};

CREATE ONLY concept_node:network_attr_address_scope CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "地址范围",
  summary: "网络节点地址所在的范围或可路由等级",
  views: ["catalog"],
  sort: 1420
};

CREATE ONLY concept_node:network_attr_membership CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "成员",
  summary: "网络节点所处的子网、前缀或路由域成员关系",
  views: ["catalog"],
  sort: 1430
};

CREATE ONLY concept_node:network_attr_next_hop CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "下一跳",
  summary: "网络节点出向可达所依赖的下一跳信息",
  views: ["catalog"],
  sort: 1440
};

CREATE ONLY concept_node:network_attr_reachability CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "可达状态",
  summary: "网络节点当前是否具备真实三层可达性",
  views: ["catalog"],
  sort: 1450
};

CREATE ONLY concept_node:network_attr_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露",
  summary: "网络节点当前是否构成网络层暴露",
  views: ["catalog"],
  sort: 1460
};

CREATE ONLY concept_node:network_attr_exposure_reason CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露原因",
  summary: "网络节点被判断为暴露的直接原因",
  views: ["catalog"],
  sort: 1470
};

CREATE ONLY concept_node:transport_attr_transport_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "传输类型",
  summary: "传输端点所属的四层传输类型",
  views: ["catalog"],
  sort: 1500
};

CREATE ONLY concept_node:transport_attr_local_identifier CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "本地传输标识",
  summary: "传输端点在本地协议栈中的标识",
  views: ["catalog"],
  sort: 1510
};

CREATE ONLY concept_node:transport_attr_mode CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "工作模式",
  summary: "传输端点当前的监听、收发或连接工作模式",
  views: ["catalog"],
  sort: 1520
};

CREATE ONLY concept_node:transport_attr_session_state CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "会话状态",
  summary: "传输端点当前的会话状态",
  views: ["catalog"],
  sort: 1530
};

CREATE ONLY concept_node:transport_attr_reachability CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "可达状态",
  summary: "传输端点当前是否可被外部对端定向到",
  views: ["catalog"],
  sort: 1540
};

CREATE ONLY concept_node:transport_attr_protection_mechanism CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "保护机制",
  summary: "传输端点所采用的 TLS、DTLS、QUIC-TLS 等保护机制",
  views: ["catalog"],
  sort: 1550
};

CREATE ONLY concept_node:transport_attr_protection_state CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "保护状态",
  summary: "传输保护是否已协商或生效",
  views: ["catalog"],
  sort: 1560
};

CREATE ONLY concept_node:transport_attr_alpn CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "ALPN",
  summary: "传输保护协商出的上层协议标识",
  views: ["catalog"],
  sort: 1570
};

CREATE ONLY concept_node:transport_attr_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露",
  summary: "传输端点当前是否构成传输层暴露",
  views: ["catalog"],
  sort: 1580
};

CREATE ONLY concept_node:transport_attr_exposure_reason CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露原因",
  summary: "传输端点被判断为暴露的直接原因",
  views: ["catalog"],
  sort: 1590
};

CREATE ONLY concept_node:app_protocol_attr_name CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "名称",
  summary: "协议接入型应用实例的名称",
  views: ["catalog"],
  sort: 2100
};

CREATE ONLY concept_node:app_protocol_attr_protocol CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "应用协议",
  summary: "协议接入型应用实例所采用的应用协议",
  views: ["catalog"],
  sort: 2110
};

CREATE ONLY concept_node:app_protocol_attr_version CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "协议版本",
  summary: "协议接入型应用实例所宣告或协商出的应用协议版本",
  views: ["catalog"],
  sort: 2120
};

CREATE ONLY concept_node:app_protocol_attr_entry_identifier CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "入口标识",
  summary: "协议接入型应用实例的入口标识",
  views: ["catalog"],
  sort: 2130
};

CREATE ONLY concept_node:app_protocol_attr_auth_method CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "认证方式",
  summary: "协议接入型应用实例要求的认证方式",
  views: ["catalog"],
  sort: 2140
};

CREATE ONLY concept_node:app_protocol_attr_reachability CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "可达状态",
  summary: "协议接入型应用实例当前是否真实可进入",
  views: ["catalog"],
  sort: 2150
};

CREATE ONLY concept_node:app_protocol_attr_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露",
  summary: "协议接入型应用实例当前是否构成应用协议暴露",
  views: ["catalog"],
  sort: 2160
};

CREATE ONLY concept_node:app_protocol_attr_exposure_reason CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露原因",
  summary: "协议接入型应用实例被判断为暴露的直接原因",
  views: ["catalog"],
  sort: 2170
};

CREATE ONLY concept_node:app_resource_attr_name CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "名称",
  summary: "资源交互型应用实例的名称",
  views: ["catalog"],
  sort: 2200
};

CREATE ONLY concept_node:app_resource_attr_resource_type CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "资源类型",
  summary: "资源交互型应用实例的资源类别",
  views: ["catalog"],
  sort: 2210
};

CREATE ONLY concept_node:app_resource_attr_resource_identifier CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "资源标识",
  summary: "资源交互型应用实例的资源标识",
  views: ["catalog"],
  sort: 2220
};

CREATE ONLY concept_node:app_resource_attr_interaction_mode CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "交互方式",
  summary: "资源交互型应用实例可被访问、调用或触发的方式",
  views: ["catalog"],
  sort: 2230
};

CREATE ONLY concept_node:app_resource_attr_auth_requirement CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "认证要求",
  summary: "资源交互型应用实例要求的认证条件",
  views: ["catalog"],
  sort: 2240
};

CREATE ONLY concept_node:app_resource_attr_visibility CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "可见性",
  summary: "资源交互型应用实例当前是否可见",
  views: ["catalog"],
  sort: 2250
};

CREATE ONLY concept_node:app_resource_attr_interactivity CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "可交互性",
  summary: "资源交互型应用实例当前是否可交互",
  views: ["catalog"],
  sort: 2260
};

CREATE ONLY concept_node:app_resource_attr_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露",
  summary: "资源交互型应用实例当前是否构成应用资源暴露",
  views: ["catalog"],
  sort: 2270
};

CREATE ONLY concept_node:app_resource_attr_exposure_reason CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_name",
  title: "暴露原因",
  summary: "资源交互型应用实例被判断为暴露的直接原因",
  views: ["catalog"],
  sort: 2280
};

CREATE ONLY concept_node:boundary_application_exposure_transport_exposure CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "应用层暴露 != 传输层暴露",
  summary: "应用层暴露与传输层暴露不是同一事实层级，不能混用",
  views: ["catalog"],
  sort: 3000
};

CREATE ONLY concept_node:boundary_business_not_application CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "业务能力 != 应用实例",
  summary: "业务能力不是应用实例，不能把交互入口对象直接当作业务结果",
  views: ["catalog"],
  sort: 3010
};

CREATE ONLY concept_node:boundary_interaction_not_business CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "交互流程 != 业务能力",
  summary: "交互流程是对业务能力的组织，不等于单个业务能力",
  views: ["catalog"],
  sort: 3020
};

CREATE ONLY concept_node:boundary_scenario_not_interaction CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "场景 != 交互流程",
  summary: "场景是多条交互流程在真实情境中的共同成立条件，不等于更大的流程",
  views: ["catalog"],
  sort: 3030
};

CREATE ONLY concept_node:boundary_norm_not_scenario CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "规范项 != 场景",
  summary: "规范项作用于场景，但不等于场景本身",
  views: ["catalog"],
  sort: 3040
};

CREATE ONLY concept_node:boundary_governance_not_norm CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "治理角色 != 规范项",
  summary: "治理角色护持规范，但不能把治理角色与规范项混为一谈",
  views: ["catalog"],
  sort: 3050
};

CREATE ONLY concept_node:boundary_tls_not_layer CONTENT {
  graph: "internet_exposure_governance",
  kind: "global_boundary",
  title: "TLS 不是单独主层",
  summary: "TLS、DTLS、QUIC-TLS 应保留在传输层中，作为保护机制而不是新主层",
  views: ["catalog"],
  sort: 3060
};

RELATE concept_node:entry->concept_edge:e1->concept_node:grammar
  CONTENT { kind: "analysis_entry", label: "分析入口", from: "entry", to: "grammar", sort: 1 };
RELATE concept_node:grammar->concept_edge:e2->concept_node:physical
  CONTENT { kind: "grammar_to_chain", label: "主链起点", from: "grammar", to: "physical", sort: 2 };
RELATE concept_node:physical->concept_edge:e3->concept_node:link
  CONTENT { kind: "main_chain", label: "承载", from: "physical", to: "link", sort: 10 };
RELATE concept_node:link->concept_edge:e4->concept_node:network
  CONTENT { kind: "main_chain", label: "承载", from: "link", to: "network", sort: 20 };
RELATE concept_node:network->concept_edge:e5->concept_node:transport
  CONTENT { kind: "main_chain", label: "承载", from: "network", to: "transport", sort: 30 };
RELATE concept_node:transport->concept_edge:e6->concept_node:application
  CONTENT { kind: "main_chain", label: "承载", from: "transport", to: "application", sort: 40 };
RELATE concept_node:application->concept_edge:e7->concept_node:business
  CONTENT { kind: "main_chain", label: "触发", from: "application", to: "business", sort: 50 };
RELATE concept_node:business->concept_edge:e8->concept_node:interaction
  CONTENT { kind: "main_chain", label: "编排", from: "business", to: "interaction", sort: 60 };
RELATE concept_node:scenario->concept_edge:e9->concept_node:interaction
  CONTENT { kind: "main_chain", label: "采用", from: "scenario", to: "interaction", sort: 70 };
RELATE concept_node:norm->concept_edge:e10->concept_node:scenario
  CONTENT { kind: "main_chain", label: "约束", from: "norm", to: "scenario", sort: 80 };
RELATE concept_node:governance->concept_edge:e11->concept_node:norm
  CONTENT { kind: "main_chain", label: "护持", from: "governance", to: "norm", sort: 90 };

RELATE concept_node:grammar->concept_edge:e100->concept_node:grammar_term_layer
  CONTENT { kind: "defines", label: "定义", from: "grammar", to: "grammar_term_layer", sort: 1000 };
RELATE concept_node:grammar->concept_edge:e101->concept_node:grammar_term_face
  CONTENT { kind: "defines", label: "定义", from: "grammar", to: "grammar_term_face", sort: 1010 };
RELATE concept_node:grammar->concept_edge:e102->concept_node:grammar_term_point
  CONTENT { kind: "defines", label: "定义", from: "grammar", to: "grammar_term_point", sort: 1020 };
RELATE concept_node:grammar->concept_edge:e103->concept_node:grammar_term_attribute
  CONTENT { kind: "defines", label: "定义", from: "grammar", to: "grammar_term_attribute", sort: 1030 };
RELATE concept_node:grammar->concept_edge:e104->concept_node:grammar_rule_face_component
  CONTENT { kind: "governs", label: "约定", from: "grammar", to: "grammar_rule_face_component", sort: 1040 };
RELATE concept_node:grammar->concept_edge:e105->concept_node:grammar_rule_point_component
  CONTENT { kind: "governs", label: "约定", from: "grammar", to: "grammar_rule_point_component", sort: 1050 };
RELATE concept_node:grammar->concept_edge:e106->concept_node:grammar_rule_instances_have_attributes
  CONTENT { kind: "governs", label: "约定", from: "grammar", to: "grammar_rule_instances_have_attributes", sort: 1060 };
RELATE concept_node:grammar->concept_edge:e107->concept_node:grammar_rule_exposure_derives_face
  CONTENT { kind: "governs", label: "约定", from: "grammar", to: "grammar_rule_exposure_derives_face", sort: 1070 };
RELATE concept_node:grammar->concept_edge:e108->concept_node:distinction_domain_type
  CONTENT { kind: "distinguishes", label: "区分", from: "grammar", to: "distinction_domain_type", sort: 1080 };
RELATE concept_node:grammar->concept_edge:e109->concept_node:distinction_instance
  CONTENT { kind: "distinguishes", label: "区分", from: "grammar", to: "distinction_instance", sort: 1090 };
RELATE concept_node:grammar->concept_edge:e110->concept_node:distinction_attribute_name
  CONTENT { kind: "distinguishes", label: "区分", from: "grammar", to: "distinction_attribute_name", sort: 1100 };
RELATE concept_node:grammar->concept_edge:e111->concept_node:distinction_attribute_value
  CONTENT { kind: "distinguishes", label: "区分", from: "grammar", to: "distinction_attribute_value", sort: 1110 };

RELATE concept_node:physical->concept_edge:e120->concept_node:physical_attr_port_type
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_port_type", sort: 1200 };
RELATE concept_node:physical->concept_edge:e121->concept_node:physical_attr_admin_state
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_admin_state", sort: 1210 };
RELATE concept_node:physical->concept_edge:e122->concept_node:physical_attr_oper_state
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_oper_state", sort: 1220 };
RELATE concept_node:physical->concept_edge:e123->concept_node:physical_attr_interface_type
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_interface_type", sort: 1230 };
RELATE concept_node:physical->concept_edge:e124->concept_node:physical_attr_medium
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_medium", sort: 1240 };
RELATE concept_node:physical->concept_edge:e125->concept_node:physical_attr_link_rate
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_link_rate", sort: 1250 };
RELATE concept_node:physical->concept_edge:e126->concept_node:physical_attr_exposed
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_exposed", sort: 1260 };
RELATE concept_node:physical->concept_edge:e127->concept_node:physical_attr_exposure_reason
  CONTENT { kind: "key_attribute", label: "关键属性", from: "physical", to: "physical_attr_exposure_reason", sort: 1270 };

RELATE concept_node:link->concept_edge:e130->concept_node:link_attr_link_type
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_link_type", sort: 1300 };
RELATE concept_node:link->concept_edge:e131->concept_node:link_attr_link_identifier
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_link_identifier", sort: 1310 };
RELATE concept_node:link->concept_edge:e132->concept_node:link_attr_mode
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_mode", sort: 1320 };
RELATE concept_node:link->concept_edge:e133->concept_node:link_attr_membership
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_membership", sort: 1330 };
RELATE concept_node:link->concept_edge:e134->concept_node:link_attr_auth_state
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_auth_state", sort: 1340 };
RELATE concept_node:link->concept_edge:e135->concept_node:link_attr_oper_state
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_oper_state", sort: 1350 };
RELATE concept_node:link->concept_edge:e136->concept_node:link_attr_exposed
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_exposed", sort: 1360 };
RELATE concept_node:link->concept_edge:e137->concept_node:link_attr_exposure_reason
  CONTENT { kind: "key_attribute", label: "关键属性", from: "link", to: "link_attr_exposure_reason", sort: 1370 };

RELATE concept_node:network->concept_edge:e140->concept_node:network_attr_network_type
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_network_type", sort: 1400 };
RELATE concept_node:network->concept_edge:e141->concept_node:network_attr_network_identifier
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_network_identifier", sort: 1410 };
RELATE concept_node:network->concept_edge:e142->concept_node:network_attr_address_scope
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_address_scope", sort: 1420 };
RELATE concept_node:network->concept_edge:e143->concept_node:network_attr_membership
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_membership", sort: 1430 };
RELATE concept_node:network->concept_edge:e144->concept_node:network_attr_next_hop
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_next_hop", sort: 1440 };
RELATE concept_node:network->concept_edge:e145->concept_node:network_attr_reachability
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_reachability", sort: 1450 };
RELATE concept_node:network->concept_edge:e146->concept_node:network_attr_exposed
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_exposed", sort: 1460 };
RELATE concept_node:network->concept_edge:e147->concept_node:network_attr_exposure_reason
  CONTENT { kind: "key_attribute", label: "关键属性", from: "network", to: "network_attr_exposure_reason", sort: 1470 };

RELATE concept_node:transport->concept_edge:e150->concept_node:transport_attr_transport_type
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_transport_type", sort: 1500 };
RELATE concept_node:transport->concept_edge:e151->concept_node:transport_attr_local_identifier
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_local_identifier", sort: 1510 };
RELATE concept_node:transport->concept_edge:e152->concept_node:transport_attr_mode
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_mode", sort: 1520 };
RELATE concept_node:transport->concept_edge:e153->concept_node:transport_attr_session_state
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_session_state", sort: 1530 };
RELATE concept_node:transport->concept_edge:e154->concept_node:transport_attr_reachability
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_reachability", sort: 1540 };
RELATE concept_node:transport->concept_edge:e155->concept_node:transport_attr_protection_mechanism
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_protection_mechanism", sort: 1550 };
RELATE concept_node:transport->concept_edge:e156->concept_node:transport_attr_protection_state
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_protection_state", sort: 1560 };
RELATE concept_node:transport->concept_edge:e157->concept_node:transport_attr_alpn
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_alpn", sort: 1570 };
RELATE concept_node:transport->concept_edge:e158->concept_node:transport_attr_exposed
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_exposed", sort: 1580 };
RELATE concept_node:transport->concept_edge:e159->concept_node:transport_attr_exposure_reason
  CONTENT { kind: "key_attribute", label: "关键属性", from: "transport", to: "transport_attr_exposure_reason", sort: 1590 };

RELATE concept_node:application->concept_edge:e200->concept_node:app_subtype_protocol_entry
  CONTENT { kind: "has_point_subtype", label: "点子类型", from: "application", to: "app_subtype_protocol_entry", sort: 2000 };
RELATE concept_node:application->concept_edge:e201->concept_node:app_subtype_resource_interaction
  CONTENT { kind: "has_point_subtype", label: "点子类型", from: "application", to: "app_subtype_resource_interaction", sort: 2010 };

RELATE concept_node:app_subtype_protocol_entry->concept_edge:e210->concept_node:app_protocol_attr_name
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_name", sort: 2100 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e211->concept_node:app_protocol_attr_protocol
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_protocol", sort: 2110 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e212->concept_node:app_protocol_attr_version
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_version", sort: 2120 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e213->concept_node:app_protocol_attr_entry_identifier
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_entry_identifier", sort: 2130 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e214->concept_node:app_protocol_attr_auth_method
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_auth_method", sort: 2140 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e215->concept_node:app_protocol_attr_reachability
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_reachability", sort: 2150 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e216->concept_node:app_protocol_attr_exposed
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_exposed", sort: 2160 };
RELATE concept_node:app_subtype_protocol_entry->concept_edge:e217->concept_node:app_protocol_attr_exposure_reason
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_protocol_entry", to: "app_protocol_attr_exposure_reason", sort: 2170 };

RELATE concept_node:app_subtype_resource_interaction->concept_edge:e220->concept_node:app_resource_attr_name
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_name", sort: 2200 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e221->concept_node:app_resource_attr_resource_type
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_resource_type", sort: 2210 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e222->concept_node:app_resource_attr_resource_identifier
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_resource_identifier", sort: 2220 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e223->concept_node:app_resource_attr_interaction_mode
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_interaction_mode", sort: 2230 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e224->concept_node:app_resource_attr_auth_requirement
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_auth_requirement", sort: 2240 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e225->concept_node:app_resource_attr_visibility
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_visibility", sort: 2250 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e226->concept_node:app_resource_attr_interactivity
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_interactivity", sort: 2260 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e227->concept_node:app_resource_attr_exposed
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_exposed", sort: 2270 };
RELATE concept_node:app_subtype_resource_interaction->concept_edge:e228->concept_node:app_resource_attr_exposure_reason
  CONTENT { kind: "key_attribute", label: "关键属性", from: "app_subtype_resource_interaction", to: "app_resource_attr_exposure_reason", sort: 2280 };

RELATE concept_node:application->concept_edge:e300->concept_node:boundary_application_exposure_transport_exposure
  CONTENT { kind: "bounded_by", label: "边界", from: "application", to: "boundary_application_exposure_transport_exposure", sort: 3000 };
RELATE concept_node:transport->concept_edge:e301->concept_node:boundary_application_exposure_transport_exposure
  CONTENT { kind: "bounded_by", label: "边界", from: "transport", to: "boundary_application_exposure_transport_exposure", sort: 3010 };
RELATE concept_node:business->concept_edge:e302->concept_node:boundary_business_not_application
  CONTENT { kind: "bounded_by", label: "边界", from: "business", to: "boundary_business_not_application", sort: 3020 };
RELATE concept_node:application->concept_edge:e303->concept_node:boundary_business_not_application
  CONTENT { kind: "bounded_by", label: "边界", from: "application", to: "boundary_business_not_application", sort: 3030 };
RELATE concept_node:interaction->concept_edge:e304->concept_node:boundary_interaction_not_business
  CONTENT { kind: "bounded_by", label: "边界", from: "interaction", to: "boundary_interaction_not_business", sort: 3040 };
RELATE concept_node:business->concept_edge:e305->concept_node:boundary_interaction_not_business
  CONTENT { kind: "bounded_by", label: "边界", from: "business", to: "boundary_interaction_not_business", sort: 3050 };
RELATE concept_node:scenario->concept_edge:e306->concept_node:boundary_scenario_not_interaction
  CONTENT { kind: "bounded_by", label: "边界", from: "scenario", to: "boundary_scenario_not_interaction", sort: 3060 };
RELATE concept_node:interaction->concept_edge:e307->concept_node:boundary_scenario_not_interaction
  CONTENT { kind: "bounded_by", label: "边界", from: "interaction", to: "boundary_scenario_not_interaction", sort: 3070 };
RELATE concept_node:norm->concept_edge:e308->concept_node:boundary_norm_not_scenario
  CONTENT { kind: "bounded_by", label: "边界", from: "norm", to: "boundary_norm_not_scenario", sort: 3080 };
RELATE concept_node:scenario->concept_edge:e309->concept_node:boundary_norm_not_scenario
  CONTENT { kind: "bounded_by", label: "边界", from: "scenario", to: "boundary_norm_not_scenario", sort: 3090 };
RELATE concept_node:governance->concept_edge:e310->concept_node:boundary_governance_not_norm
  CONTENT { kind: "bounded_by", label: "边界", from: "governance", to: "boundary_governance_not_norm", sort: 3100 };
RELATE concept_node:norm->concept_edge:e311->concept_node:boundary_governance_not_norm
  CONTENT { kind: "bounded_by", label: "边界", from: "norm", to: "boundary_governance_not_norm", sort: 3110 };
RELATE concept_node:transport->concept_edge:e312->concept_node:boundary_tls_not_layer
  CONTENT { kind: "bounded_by", label: "边界", from: "transport", to: "boundary_tls_not_layer", sort: 3120 };

CREATE ONLY concept_node:relation_type_belongs_to CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "归属关系",
  summary: "点属于哪个面、面属于哪个层的关系类型",
  views: ["catalog"],
  sort: 4000
};

CREATE ONLY concept_node:relation_type_derivation CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "派生关系",
  summary: "由条件从现有面或点派生出新子面、新点集的关系类型",
  views: ["catalog"],
  sort: 4010
};

CREATE ONLY concept_node:relation_type_connection CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "连接关系",
  summary: "两个物理点之间形成真实连接的关系类型",
  layer_ref: "physical",
  views: ["catalog"],
  sort: 4020
};

CREATE ONLY concept_node:relation_type_attachment CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "附着关系",
  summary: "某个部件附着在点实例上的关系类型",
  layer_ref: "physical",
  views: ["catalog"],
  sort: 4030
};

CREATE ONLY concept_node:relation_type_carrier CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "承载关系",
  summary: "下层点实例承载上层点实例的关系类型",
  views: ["catalog"],
  sort: 4040
};

CREATE ONLY concept_node:relation_type_trigger CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "触发关系",
  summary: "应用层资源交互型实例引发业务能力的关系类型",
  layer_ref: "business",
  views: ["catalog"],
  sort: 4050
};

CREATE ONLY concept_node:relation_type_orchestration CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "编排关系",
  summary: "交互流程组织多个业务能力的关系类型",
  layer_ref: "interaction",
  views: ["catalog"],
  sort: 4060
};

CREATE ONLY concept_node:relation_type_adoption CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "采用关系",
  summary: "场景采用一组交互流程的关系类型",
  layer_ref: "scenario",
  views: ["catalog"],
  sort: 4070
};

CREATE ONLY concept_node:relation_type_constraint CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "约束关系",
  summary: "规范项作用于场景的关系类型",
  layer_ref: "norm",
  views: ["catalog"],
  sort: 4080
};

CREATE ONLY concept_node:relation_type_uphold CONTENT {
  graph: "internet_exposure_governance",
  kind: "relation_type",
  title: "护持关系",
  summary: "治理角色使规范可被稳定传导的关系类型",
  layer_ref: "governance",
  views: ["catalog"],
  sort: 4090
};

CREATE ONLY concept_node:physical_face_access CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "物理接入面",
  summary: "物理层的原生面，用来承载某个被描述实体的物理端口",
  layer_ref: "physical",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5000
};

CREATE ONLY concept_node:physical_face_enabled CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "物理启用面",
  summary: "由管理状态 = enabled 的物理端口构成的派生面",
  layer_ref: "physical",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5010
};

CREATE ONLY concept_node:physical_face_connected CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "物理连通面",
  summary: "由运行状态 = up 且存在真实链路的物理端口构成的派生面",
  layer_ref: "physical",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5020
};

CREATE ONLY concept_node:physical_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "物理暴露面",
  summary: "由暴露 = true 的物理端口构成的派生面",
  layer_ref: "physical",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5030
};

CREATE ONLY concept_node:link_face_access CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "链路接入面",
  summary: "链路层的原生面，用来承载某个被描述实体的链路接口",
  layer_ref: "link",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5040
};

CREATE ONLY concept_node:link_face_enabled CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "链路启用面",
  summary: "由管理上已启用的链路接口构成的派生面",
  layer_ref: "link",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5050
};

CREATE ONLY concept_node:link_face_domain CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "链路成域面",
  summary: "由已加入真实二层域的链路接口构成的派生面",
  layer_ref: "link",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5060
};

CREATE ONLY concept_node:link_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "链路暴露面",
  summary: "由暴露 = true 的链路接口构成的派生面",
  layer_ref: "link",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5070
};

CREATE ONLY concept_node:network_face_access CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "网络接入面",
  summary: "网络层的原生面，用来承载某个被描述实体的网络节点",
  layer_ref: "network",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5080
};

CREATE ONLY concept_node:network_face_configured CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "网络配置面",
  summary: "由已拥有有效网络标识的网络节点构成的派生面",
  layer_ref: "network",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5090
};

CREATE ONLY concept_node:network_face_reachable CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "网络可达面",
  summary: "由已具备真实三层可达性的网络节点构成的派生面",
  layer_ref: "network",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5100
};

CREATE ONLY concept_node:network_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "网络暴露面",
  summary: "由暴露 = true 的网络节点构成的派生面",
  layer_ref: "network",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5110
};

CREATE ONLY concept_node:transport_face_access CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "传输接入面",
  summary: "传输层的原生面，用来承载某个被描述实体的传输端点",
  layer_ref: "transport",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5120
};

CREATE ONLY concept_node:transport_face_listening CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "传输监听面",
  summary: "由工作模式 = listen 或 datagram-listen 的传输端点构成的派生面",
  layer_ref: "transport",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5130
};

CREATE ONLY concept_node:transport_face_protection CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "传输保护面",
  summary: "由保护机制 != none 的传输端点构成的派生面",
  layer_ref: "transport",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5140
};

CREATE ONLY concept_node:transport_face_session CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "传输会话面",
  summary: "由存在真实传输会话的端点构成的派生面",
  layer_ref: "transport",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5150
};

CREATE ONLY concept_node:transport_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "传输暴露面",
  summary: "由暴露 = true 的传输端点构成的派生面",
  layer_ref: "transport",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5160
};

CREATE ONLY concept_node:application_face_protocol_entry CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "应用协议接入面",
  summary: "应用层的原生面，用来承载所有协议接入型应用实例",
  layer_ref: "application",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5170
};

CREATE ONLY concept_node:application_face_resource_interaction CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "应用资源交互面",
  summary: "应用层的原生面，用来承载所有资源交互型应用实例",
  layer_ref: "application",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5180
};

CREATE ONLY concept_node:application_face_protocol_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "应用协议暴露面",
  summary: "由已真实可进入的协议接入型应用实例构成的派生面",
  layer_ref: "application",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5190
};

CREATE ONLY concept_node:application_face_resource_visible CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "应用资源可见面",
  summary: "由当前已可被外界看到的资源交互型应用实例构成的派生面",
  layer_ref: "application",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5200
};

CREATE ONLY concept_node:application_face_resource_interactive CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "应用资源可交互面",
  summary: "由当前已可被请求、调用或触发的资源交互型应用实例构成的派生面",
  layer_ref: "application",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5210
};

CREATE ONLY concept_node:application_face_resource_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "应用资源暴露面",
  summary: "由暴露 = true 的资源交互型应用实例构成的派生面",
  layer_ref: "application",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5220
};

CREATE ONLY concept_node:business_face_capability CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "业务能力面",
  summary: "业务层的原生面，用来承载真实业务能力",
  layer_ref: "business",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5230
};

CREATE ONLY concept_node:business_face_triggerable CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "业务可触发面",
  summary: "由当前可被应用层触发的业务能力构成的派生面",
  layer_ref: "business",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5240
};

CREATE ONLY concept_node:business_face_change CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "业务变更面",
  summary: "由会改变业务状态的业务能力构成的派生面",
  layer_ref: "business",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5250
};

CREATE ONLY concept_node:business_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "业务暴露面",
  summary: "由暴露 = true 的业务能力构成的派生面",
  layer_ref: "business",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5260
};

CREATE ONLY concept_node:interaction_face_process CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "交互流程面",
  summary: "交互层的原生面，用来承载交互流程",
  layer_ref: "interaction",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5270
};

CREATE ONLY concept_node:interaction_face_enterable CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "交互可进入面",
  summary: "由当前可被用户进入的交互流程构成的派生面",
  layer_ref: "interaction",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5280
};

CREATE ONLY concept_node:interaction_face_confirmable CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "交互确认面",
  summary: "由包含确认、审批、确认回执等动作的交互流程构成的派生面",
  layer_ref: "interaction",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5290
};

CREATE ONLY concept_node:interaction_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "交互暴露面",
  summary: "由暴露 = true 的交互流程构成的派生面",
  layer_ref: "interaction",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5300
};

CREATE ONLY concept_node:scenario_face_base CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "场景面",
  summary: "场景层的原生面，用来承载真实场景",
  layer_ref: "scenario",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5310
};

CREATE ONLY concept_node:scenario_face_eligible CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "场景可落入面",
  summary: "由当前条件下可实际落入的场景构成的派生面",
  layer_ref: "scenario",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5320
};

CREATE ONLY concept_node:scenario_face_constrained CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "场景受限面",
  summary: "由受到角色、条件或环境限制的场景构成的派生面",
  layer_ref: "scenario",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5330
};

CREATE ONLY concept_node:scenario_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "场景暴露面",
  summary: "由暴露 = true 的场景构成的派生面",
  layer_ref: "scenario",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5340
};

CREATE ONLY concept_node:norm_face_base CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "规范面",
  summary: "规范层的原生面，用来承载规范项",
  layer_ref: "norm",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5350
};

CREATE ONLY concept_node:norm_face_required CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "规范要求面",
  summary: "由必须怎样的规范项构成的派生面",
  layer_ref: "norm",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5360
};

CREATE ONLY concept_node:norm_face_prohibited CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "规范禁止面",
  summary: "由不能怎样的规范项构成的派生面",
  layer_ref: "norm",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5370
};

CREATE ONLY concept_node:norm_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "规范暴露面",
  summary: "由暴露 = true 的规范项构成的派生面",
  layer_ref: "norm",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5380
};

CREATE ONLY concept_node:governance_face_role CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "治理角色面",
  summary: "治理层的原生面，用来承载治理角色",
  layer_ref: "governance",
  details: ["原生面"],
  views: ["catalog"],
  sort: 5390
};

CREATE ONLY concept_node:governance_face_adjudication CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "治理裁决面",
  summary: "由当前承担解释权与决定权的治理角色构成的派生面",
  layer_ref: "governance",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5400
};

CREATE ONLY concept_node:governance_face_correction CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "治理纠偏面",
  summary: "由当前承担监督与纠偏职责的治理角色构成的派生面",
  layer_ref: "governance",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5410
};

CREATE ONLY concept_node:governance_face_exposed CONTENT {
  graph: "internet_exposure_governance",
  kind: "face_instance",
  title: "治理暴露面",
  summary: "由暴露 = true 的治理角色构成的派生面",
  layer_ref: "governance",
  details: ["派生面"],
  views: ["catalog"],
  sort: 5420
};

CREATE ONLY concept_node:physical_point_wired_port_a CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "有线端口A",
  summary: "示例物理端口实例，管理状态 enabled，运行状态 up，暴露 = true",
  layer_ref: "physical",
  point_name: "物理端口",
  details: ["端口类型 = 有线端口", "接口类型 = 光口", "接口速率 = 10G", "暴露 = true"],
  views: ["catalog"],
  sort: 6000
};

CREATE ONLY concept_node:link_point_eth0 CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "eth0",
  summary: "示例链路接口实例，已加入真实二层域，暴露 = true",
  layer_ref: "link",
  point_name: "链路接口",
  details: ["链路类型 = Ethernet", "工作模式 = access", "成员 = VLAN 100", "暴露 = true"],
  views: ["catalog"],
  sort: 6010
};

CREATE ONLY concept_node:network_point_net_eth0_v4 CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "net-eth0-v4",
  summary: "示例网络节点实例，已拥有 IPv4 身份并具备三层可达性",
  layer_ref: "network",
  point_name: "网络节点",
  details: ["网络类型 = IPv4", "网络标识 = 10.10.100.12/24", "可达状态 = reachable", "暴露 = true"],
  views: ["catalog"],
  sort: 6020
};

CREATE ONLY concept_node:transport_point_tcp_443 CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "tcp-443",
  summary: "示例传输端点实例，工作模式 listen，保护机制 TLS1.3，暴露 = true",
  layer_ref: "transport",
  point_name: "传输端点",
  details: ["传输类型 = TCP", "本地传输标识 = 10.10.100.12:443/tcp", "ALPN = h2,http/1.1", "暴露 = true"],
  views: ["catalog"],
  sort: 6030
};

CREATE ONLY concept_node:application_point_https_main_entry CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "https-main-entry",
  summary: "示例协议接入型应用实例，外界通过 HTTPS 进入应用资源空间",
  layer_ref: "application",
  point_name: "应用实例",
  details: ["子类型 = 协议接入型应用实例", "应用协议 = HTTPS", "协议版本 = HTTP/1.1 + h2", "暴露 = true"],
  views: ["catalog"],
  sort: 6040
};

CREATE ONLY concept_node:application_point_api_orders_list CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "api-orders-list",
  summary: "示例资源交互型应用实例，提供订单列表 API 访问能力",
  layer_ref: "application",
  point_name: "应用实例",
  details: ["子类型 = 资源交互型应用实例", "资源类型 = API", "资源标识 = /api/orders", "暴露 = true"],
  views: ["catalog"],
  sort: 6050
};

CREATE ONLY concept_node:business_point_orders_query CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "orders-query",
  summary: "示例业务能力实例，完成订单数据查询这一真实业务效果",
  layer_ref: "business",
  point_name: "业务能力",
  details: ["可触发 = true", "变更性 = false", "暴露 = true"],
  views: ["catalog"],
  sort: 6060
};

CREATE ONLY concept_node:interaction_point_orders_browse CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "orders-browse",
  summary: "示例交互流程实例，把订单查询能力组织成浏览流程",
  layer_ref: "interaction",
  point_name: "交互流程",
  details: ["可进入 = true", "包含确认 = false", "暴露 = true"],
  views: ["catalog"],
  sort: 6070
};

CREATE ONLY concept_node:scenario_point_order_anomaly_investigation CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "order-anomaly-investigation",
  summary: "示例场景实例，在订单异常核查情境下组织交互流程和角色约束",
  layer_ref: "scenario",
  point_name: "场景",
  details: ["可落入 = true", "受限 = true", "暴露 = true"],
  views: ["catalog"],
  sort: 6080
};

CREATE ONLY concept_node:norm_point_order_anomaly_standard CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "order-anomaly-standard",
  summary: "示例规范项实例，描述订单异常核查时必须遵守的核查规范",
  layer_ref: "norm",
  point_name: "规范项",
  details: ["规范类型 = required", "暴露 = true"],
  views: ["catalog"],
  sort: 6090
};

CREATE ONLY concept_node:governance_point_order_anomaly_governor CONTENT {
  graph: "internet_exposure_governance",
  kind: "point_instance",
  title: "order-anomaly-governor",
  summary: "示例治理角色实例，承担订单异常核查规范的解释、授权和纠偏职责",
  layer_ref: "governance",
  point_name: "治理角色",
  details: ["解释权 = true", "监督权 = true", "纠偏权 = true"],
  views: ["catalog"],
  sort: 6100
};

CREATE ONLY concept_node:stix_identity CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Identity",
  summary: "用于稳定表达某个实体、对象或责任主体的身份，不替代我们的领域概念，只作为底层复用轮子",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7000
};

CREATE ONLY concept_node:stix_relationship CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Relationship",
  summary: "把关系当作第一类对象表达，适合承接归属、承载、触发、编排、采用、约束、护持等关系类型",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7010
};

CREATE ONLY concept_node:stix_observed_data CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Observed Data",
  summary: "承接对层、面、点、属性的原始观测记录，用来区分事实与解释",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7020
};

CREATE ONLY concept_node:stix_sighting CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Sighting",
  summary: "表达某个事实、状态或模式被实际看到过一次的命中记录",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7030
};

CREATE ONLY concept_node:stix_note CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Note",
  summary: "承接人工补充说明，不把说明性文本直接混入原始事实对象",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7040
};

CREATE ONLY concept_node:stix_opinion CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Opinion",
  summary: "承接人工判断、研判与倾向，不把判断伪装成事实",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7050
};

CREATE ONLY concept_node:stix_report CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Report",
  summary: "承接成体系的结论表达，是比 Note 更完整的外层结果容器",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7060
};

CREATE ONLY concept_node:stix_grouping CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_reuse",
  title: "Grouping",
  summary: "把一组相关对象先组织起来，而不急着宣称它们已经形成新的稳定对象",
  catalog_group: "STIX 复用",
  views: ["catalog"],
  sort: 7070
};

CREATE ONLY concept_node:attr_value_enabled CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "enabled",
  summary: "属性值样本，表示对象在管理上已被启用",
  catalog_group: "属性值样本",
  views: ["catalog"],
  sort: 7200
};

CREATE ONLY concept_node:attr_value_up CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "up",
  summary: "属性值样本，表示对象处于运行中或链路已连通状态",
  catalog_group: "属性值样本",
  views: ["catalog"],
  sort: 7210
};

CREATE ONLY concept_node:attr_value_reachable CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "reachable",
  summary: "属性值样本，表示对象具备真实可达性",
  catalog_group: "属性值样本",
  views: ["catalog"],
  sort: 7220
};

CREATE ONLY concept_node:attr_value_true CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "true",
  summary: "属性值样本，表示某布尔性质当前成立",
  catalog_group: "属性值样本",
  views: ["catalog"],
  sort: 7230
};

CREATE ONLY concept_node:attr_value_tls13 CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "TLS1.3",
  summary: "属性值样本，表示传输保护机制为 TLS 1.3",
  catalog_group: "属性值样本",
  layer_ref: "transport",
  views: ["catalog"],
  sort: 7240
};

CREATE ONLY concept_node:attr_value_h2_http11 CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "h2,http/1.1",
  summary: "属性值样本，表示 ALPN 协商结果为 h2 与 http/1.1",
  catalog_group: "属性值样本",
  layer_ref: "transport",
  views: ["catalog"],
  sort: 7250
};

CREATE ONLY concept_node:attr_value_api_orders CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "/api/orders",
  summary: "属性值样本，表示资源交互型应用实例的资源标识",
  catalog_group: "属性值样本",
  layer_ref: "application",
  views: ["catalog"],
  sort: 7260
};

CREATE ONLY concept_node:attr_value_ipv4 CONTENT {
  graph: "internet_exposure_governance",
  kind: "attribute_value",
  title: "IPv4",
  summary: "属性值样本，表示网络类型或身份类型为 IPv4",
  catalog_group: "属性值样本",
  layer_ref: "network",
  views: ["catalog"],
  sort: 7270
};

CREATE ONLY concept_node:stix_sample_observed_port_a CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_sample",
  title: "Observed Data 样本：有线端口A观测",
  summary: "示例观测快照，记录某次对有线端口A管理状态、运行状态与暴露状态的原始观察",
  catalog_group: "STIX 样本",
  layer_ref: "physical",
  details: ["时间 = 2026-04-05T10:00:00Z", "观测对象 = 有线端口A", "原始记录，不等于解释结论"],
  views: ["catalog"],
  sort: 7300
};

CREATE ONLY concept_node:stix_sample_sighting_tcp443 CONTENT {
  graph: "internet_exposure_governance",
  kind: "stix_sample",
  title: "Sighting 样本：tcp-443 暴露命中",
  summary: "示例命中记录，表示某次真实观察中 tcp-443 被看到处于可达且暴露状态",
  catalog_group: "STIX 样本",
  layer_ref: "transport",
  details: ["时间 = 2026-04-05T10:05:00Z", "命中对象 = tcp-443", "表示被看到过一次"],
  views: ["catalog"],
  sort: 7310
};

RELATE concept_node:relation_type_belongs_to->concept_edge:e400->concept_node:grammar
  CONTENT { kind: "framed_by", label: "语法约束", from: "relation_type_belongs_to", to: "grammar", sort: 4000 };
RELATE concept_node:relation_type_derivation->concept_edge:e401->concept_node:grammar
  CONTENT { kind: "framed_by", label: "语法约束", from: "relation_type_derivation", to: "grammar", sort: 4010 };
RELATE concept_node:relation_type_connection->concept_edge:e402->concept_node:physical
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_connection", to: "physical", sort: 4020 };
RELATE concept_node:relation_type_attachment->concept_edge:e403->concept_node:physical
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_attachment", to: "physical", sort: 4030 };
RELATE concept_node:relation_type_carrier->concept_edge:e404->concept_node:application
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_carrier", to: "application", sort: 4040 };
RELATE concept_node:relation_type_carrier->concept_edge:e405->concept_node:transport
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_carrier", to: "transport", sort: 4050 };
RELATE concept_node:relation_type_trigger->concept_edge:e406->concept_node:business
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_trigger", to: "business", sort: 4060 };
RELATE concept_node:relation_type_orchestration->concept_edge:e407->concept_node:interaction
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_orchestration", to: "interaction", sort: 4070 };
RELATE concept_node:relation_type_adoption->concept_edge:e408->concept_node:scenario
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_adoption", to: "scenario", sort: 4080 };
RELATE concept_node:relation_type_constraint->concept_edge:e409->concept_node:norm
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_constraint", to: "norm", sort: 4090 };
RELATE concept_node:relation_type_uphold->concept_edge:e410->concept_node:governance
  CONTENT { kind: "used_in_layer", label: "用于", from: "relation_type_uphold", to: "governance", sort: 4100 };

RELATE concept_node:physical->concept_edge:e500->concept_node:physical_face_access
  CONTENT { kind: "has_face", label: "原生面", from: "physical", to: "physical_face_access", sort: 5000 };
RELATE concept_node:physical_face_access->concept_edge:e501->concept_node:physical_face_enabled
  CONTENT { kind: "derives_face", label: "派生", from: "physical_face_access", to: "physical_face_enabled", sort: 5010 };
RELATE concept_node:physical_face_access->concept_edge:e502->concept_node:physical_face_connected
  CONTENT { kind: "derives_face", label: "派生", from: "physical_face_access", to: "physical_face_connected", sort: 5020 };
RELATE concept_node:physical_face_access->concept_edge:e503->concept_node:physical_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "physical_face_access", to: "physical_face_exposed", sort: 5030 };

RELATE concept_node:link->concept_edge:e504->concept_node:link_face_access
  CONTENT { kind: "has_face", label: "原生面", from: "link", to: "link_face_access", sort: 5040 };
RELATE concept_node:link_face_access->concept_edge:e505->concept_node:link_face_enabled
  CONTENT { kind: "derives_face", label: "派生", from: "link_face_access", to: "link_face_enabled", sort: 5050 };
RELATE concept_node:link_face_access->concept_edge:e506->concept_node:link_face_domain
  CONTENT { kind: "derives_face", label: "派生", from: "link_face_access", to: "link_face_domain", sort: 5060 };
RELATE concept_node:link_face_access->concept_edge:e507->concept_node:link_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "link_face_access", to: "link_face_exposed", sort: 5070 };

RELATE concept_node:network->concept_edge:e508->concept_node:network_face_access
  CONTENT { kind: "has_face", label: "原生面", from: "network", to: "network_face_access", sort: 5080 };
RELATE concept_node:network_face_access->concept_edge:e509->concept_node:network_face_configured
  CONTENT { kind: "derives_face", label: "派生", from: "network_face_access", to: "network_face_configured", sort: 5090 };
RELATE concept_node:network_face_access->concept_edge:e510->concept_node:network_face_reachable
  CONTENT { kind: "derives_face", label: "派生", from: "network_face_access", to: "network_face_reachable", sort: 5100 };
RELATE concept_node:network_face_access->concept_edge:e511->concept_node:network_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "network_face_access", to: "network_face_exposed", sort: 5110 };

RELATE concept_node:transport->concept_edge:e512->concept_node:transport_face_access
  CONTENT { kind: "has_face", label: "原生面", from: "transport", to: "transport_face_access", sort: 5120 };
RELATE concept_node:transport_face_access->concept_edge:e513->concept_node:transport_face_listening
  CONTENT { kind: "derives_face", label: "派生", from: "transport_face_access", to: "transport_face_listening", sort: 5130 };
RELATE concept_node:transport_face_access->concept_edge:e514->concept_node:transport_face_protection
  CONTENT { kind: "derives_face", label: "派生", from: "transport_face_access", to: "transport_face_protection", sort: 5140 };
RELATE concept_node:transport_face_access->concept_edge:e515->concept_node:transport_face_session
  CONTENT { kind: "derives_face", label: "派生", from: "transport_face_access", to: "transport_face_session", sort: 5150 };
RELATE concept_node:transport_face_access->concept_edge:e516->concept_node:transport_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "transport_face_access", to: "transport_face_exposed", sort: 5160 };

RELATE concept_node:application->concept_edge:e517->concept_node:application_face_protocol_entry
  CONTENT { kind: "has_face", label: "原生面", from: "application", to: "application_face_protocol_entry", sort: 5170 };
RELATE concept_node:application->concept_edge:e518->concept_node:application_face_resource_interaction
  CONTENT { kind: "has_face", label: "原生面", from: "application", to: "application_face_resource_interaction", sort: 5180 };
RELATE concept_node:application_face_protocol_entry->concept_edge:e519->concept_node:application_face_protocol_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "application_face_protocol_entry", to: "application_face_protocol_exposed", sort: 5190 };
RELATE concept_node:application_face_resource_interaction->concept_edge:e520->concept_node:application_face_resource_visible
  CONTENT { kind: "derives_face", label: "派生", from: "application_face_resource_interaction", to: "application_face_resource_visible", sort: 5200 };
RELATE concept_node:application_face_resource_interaction->concept_edge:e521->concept_node:application_face_resource_interactive
  CONTENT { kind: "derives_face", label: "派生", from: "application_face_resource_interaction", to: "application_face_resource_interactive", sort: 5210 };
RELATE concept_node:application_face_resource_interaction->concept_edge:e522->concept_node:application_face_resource_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "application_face_resource_interaction", to: "application_face_resource_exposed", sort: 5220 };

RELATE concept_node:business->concept_edge:e523->concept_node:business_face_capability
  CONTENT { kind: "has_face", label: "原生面", from: "business", to: "business_face_capability", sort: 5230 };
RELATE concept_node:business_face_capability->concept_edge:e524->concept_node:business_face_triggerable
  CONTENT { kind: "derives_face", label: "派生", from: "business_face_capability", to: "business_face_triggerable", sort: 5240 };
RELATE concept_node:business_face_capability->concept_edge:e525->concept_node:business_face_change
  CONTENT { kind: "derives_face", label: "派生", from: "business_face_capability", to: "business_face_change", sort: 5250 };
RELATE concept_node:business_face_capability->concept_edge:e526->concept_node:business_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "business_face_capability", to: "business_face_exposed", sort: 5260 };

RELATE concept_node:interaction->concept_edge:e527->concept_node:interaction_face_process
  CONTENT { kind: "has_face", label: "原生面", from: "interaction", to: "interaction_face_process", sort: 5270 };
RELATE concept_node:interaction_face_process->concept_edge:e528->concept_node:interaction_face_enterable
  CONTENT { kind: "derives_face", label: "派生", from: "interaction_face_process", to: "interaction_face_enterable", sort: 5280 };
RELATE concept_node:interaction_face_process->concept_edge:e529->concept_node:interaction_face_confirmable
  CONTENT { kind: "derives_face", label: "派生", from: "interaction_face_process", to: "interaction_face_confirmable", sort: 5290 };
RELATE concept_node:interaction_face_process->concept_edge:e530->concept_node:interaction_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "interaction_face_process", to: "interaction_face_exposed", sort: 5300 };

RELATE concept_node:scenario->concept_edge:e531->concept_node:scenario_face_base
  CONTENT { kind: "has_face", label: "原生面", from: "scenario", to: "scenario_face_base", sort: 5310 };
RELATE concept_node:scenario_face_base->concept_edge:e532->concept_node:scenario_face_eligible
  CONTENT { kind: "derives_face", label: "派生", from: "scenario_face_base", to: "scenario_face_eligible", sort: 5320 };
RELATE concept_node:scenario_face_base->concept_edge:e533->concept_node:scenario_face_constrained
  CONTENT { kind: "derives_face", label: "派生", from: "scenario_face_base", to: "scenario_face_constrained", sort: 5330 };
RELATE concept_node:scenario_face_base->concept_edge:e534->concept_node:scenario_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "scenario_face_base", to: "scenario_face_exposed", sort: 5340 };

RELATE concept_node:norm->concept_edge:e535->concept_node:norm_face_base
  CONTENT { kind: "has_face", label: "原生面", from: "norm", to: "norm_face_base", sort: 5350 };
RELATE concept_node:norm_face_base->concept_edge:e536->concept_node:norm_face_required
  CONTENT { kind: "derives_face", label: "派生", from: "norm_face_base", to: "norm_face_required", sort: 5360 };
RELATE concept_node:norm_face_base->concept_edge:e537->concept_node:norm_face_prohibited
  CONTENT { kind: "derives_face", label: "派生", from: "norm_face_base", to: "norm_face_prohibited", sort: 5370 };
RELATE concept_node:norm_face_base->concept_edge:e538->concept_node:norm_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "norm_face_base", to: "norm_face_exposed", sort: 5380 };

RELATE concept_node:governance->concept_edge:e539->concept_node:governance_face_role
  CONTENT { kind: "has_face", label: "原生面", from: "governance", to: "governance_face_role", sort: 5390 };
RELATE concept_node:governance_face_role->concept_edge:e540->concept_node:governance_face_adjudication
  CONTENT { kind: "derives_face", label: "派生", from: "governance_face_role", to: "governance_face_adjudication", sort: 5400 };
RELATE concept_node:governance_face_role->concept_edge:e541->concept_node:governance_face_correction
  CONTENT { kind: "derives_face", label: "派生", from: "governance_face_role", to: "governance_face_correction", sort: 5410 };
RELATE concept_node:governance_face_role->concept_edge:e542->concept_node:governance_face_exposed
  CONTENT { kind: "derives_face", label: "派生", from: "governance_face_role", to: "governance_face_exposed", sort: 5420 };

RELATE concept_node:physical_face_access->concept_edge:e600->concept_node:physical_point_wired_port_a
  CONTENT { kind: "contains_point", label: "包含点", from: "physical_face_access", to: "physical_point_wired_port_a", sort: 6000 };
RELATE concept_node:link_face_access->concept_edge:e601->concept_node:link_point_eth0
  CONTENT { kind: "contains_point", label: "包含点", from: "link_face_access", to: "link_point_eth0", sort: 6010 };
RELATE concept_node:network_face_access->concept_edge:e602->concept_node:network_point_net_eth0_v4
  CONTENT { kind: "contains_point", label: "包含点", from: "network_face_access", to: "network_point_net_eth0_v4", sort: 6020 };
RELATE concept_node:transport_face_access->concept_edge:e603->concept_node:transport_point_tcp_443
  CONTENT { kind: "contains_point", label: "包含点", from: "transport_face_access", to: "transport_point_tcp_443", sort: 6030 };
RELATE concept_node:application_face_protocol_entry->concept_edge:e604->concept_node:application_point_https_main_entry
  CONTENT { kind: "contains_point", label: "包含点", from: "application_face_protocol_entry", to: "application_point_https_main_entry", sort: 6040 };
RELATE concept_node:application_face_resource_interaction->concept_edge:e605->concept_node:application_point_api_orders_list
  CONTENT { kind: "contains_point", label: "包含点", from: "application_face_resource_interaction", to: "application_point_api_orders_list", sort: 6050 };
RELATE concept_node:business_face_capability->concept_edge:e606->concept_node:business_point_orders_query
  CONTENT { kind: "contains_point", label: "包含点", from: "business_face_capability", to: "business_point_orders_query", sort: 6060 };
RELATE concept_node:interaction_face_process->concept_edge:e607->concept_node:interaction_point_orders_browse
  CONTENT { kind: "contains_point", label: "包含点", from: "interaction_face_process", to: "interaction_point_orders_browse", sort: 6070 };
RELATE concept_node:scenario_face_base->concept_edge:e608->concept_node:scenario_point_order_anomaly_investigation
  CONTENT { kind: "contains_point", label: "包含点", from: "scenario_face_base", to: "scenario_point_order_anomaly_investigation", sort: 6080 };
RELATE concept_node:norm_face_base->concept_edge:e609->concept_node:norm_point_order_anomaly_standard
  CONTENT { kind: "contains_point", label: "包含点", from: "norm_face_base", to: "norm_point_order_anomaly_standard", sort: 6090 };
RELATE concept_node:governance_face_role->concept_edge:e610->concept_node:governance_point_order_anomaly_governor
  CONTENT { kind: "contains_point", label: "包含点", from: "governance_face_role", to: "governance_point_order_anomaly_governor", sort: 6100 };

RELATE concept_node:physical_point_wired_port_a->concept_edge:e611->concept_node:link_point_eth0
  CONTENT { kind: "instance_carried", label: "承载示例", from: "physical_point_wired_port_a", to: "link_point_eth0", sort: 6110 };
RELATE concept_node:link_point_eth0->concept_edge:e612->concept_node:network_point_net_eth0_v4
  CONTENT { kind: "instance_carried", label: "承载示例", from: "link_point_eth0", to: "network_point_net_eth0_v4", sort: 6120 };
RELATE concept_node:network_point_net_eth0_v4->concept_edge:e613->concept_node:transport_point_tcp_443
  CONTENT { kind: "instance_carried", label: "承载示例", from: "network_point_net_eth0_v4", to: "transport_point_tcp_443", sort: 6130 };
RELATE concept_node:transport_point_tcp_443->concept_edge:e614->concept_node:application_point_https_main_entry
  CONTENT { kind: "instance_carried", label: "承载示例", from: "transport_point_tcp_443", to: "application_point_https_main_entry", sort: 6140 };
RELATE concept_node:application_point_https_main_entry->concept_edge:e615->concept_node:application_point_api_orders_list
  CONTENT { kind: "instance_entry_to_resource", label: "进入资源空间", from: "application_point_https_main_entry", to: "application_point_api_orders_list", sort: 6150 };
RELATE concept_node:application_point_api_orders_list->concept_edge:e616->concept_node:business_point_orders_query
  CONTENT { kind: "instance_trigger", label: "触发示例", from: "application_point_api_orders_list", to: "business_point_orders_query", sort: 6160 };
RELATE concept_node:business_point_orders_query->concept_edge:e617->concept_node:interaction_point_orders_browse
  CONTENT { kind: "instance_orchestrated_into", label: "编排示例", from: "business_point_orders_query", to: "interaction_point_orders_browse", sort: 6170 };
RELATE concept_node:scenario_point_order_anomaly_investigation->concept_edge:e618->concept_node:interaction_point_orders_browse
  CONTENT { kind: "instance_adoption", label: "采用示例", from: "scenario_point_order_anomaly_investigation", to: "interaction_point_orders_browse", sort: 6180 };
RELATE concept_node:norm_point_order_anomaly_standard->concept_edge:e619->concept_node:scenario_point_order_anomaly_investigation
  CONTENT { kind: "instance_constraint", label: "约束示例", from: "norm_point_order_anomaly_standard", to: "scenario_point_order_anomaly_investigation", sort: 6190 };
RELATE concept_node:governance_point_order_anomaly_governor->concept_edge:e620->concept_node:norm_point_order_anomaly_standard
  CONTENT { kind: "instance_uphold", label: "护持示例", from: "governance_point_order_anomaly_governor", to: "norm_point_order_anomaly_standard", sort: 6200 };

RELATE concept_node:stix_identity->concept_edge:e700->concept_node:distinction_instance
  CONTENT { kind: "stix_reuse", label: "支撑实例身份", from: "stix_identity", to: "distinction_instance", sort: 7000 };
RELATE concept_node:stix_identity->concept_edge:e701->concept_node:governance_point_order_anomaly_governor
  CONTENT { kind: "stix_reuse", label: "可表达其身份", from: "stix_identity", to: "governance_point_order_anomaly_governor", sort: 7010 };
RELATE concept_node:stix_relationship->concept_edge:e702->concept_node:relation_type_belongs_to
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_belongs_to", sort: 7020 };
RELATE concept_node:stix_relationship->concept_edge:e703->concept_node:relation_type_carrier
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_carrier", sort: 7030 };
RELATE concept_node:stix_relationship->concept_edge:e704->concept_node:relation_type_trigger
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_trigger", sort: 7040 };
RELATE concept_node:stix_relationship->concept_edge:e705->concept_node:relation_type_orchestration
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_orchestration", sort: 7050 };
RELATE concept_node:stix_relationship->concept_edge:e706->concept_node:relation_type_adoption
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_adoption", sort: 7060 };
RELATE concept_node:stix_relationship->concept_edge:e707->concept_node:relation_type_constraint
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_constraint", sort: 7070 };
RELATE concept_node:stix_relationship->concept_edge:e708->concept_node:relation_type_uphold
  CONTENT { kind: "stix_reuse", label: "可复用表达", from: "stix_relationship", to: "relation_type_uphold", sort: 7080 };
RELATE concept_node:stix_observed_data->concept_edge:e709->concept_node:entry
  CONTENT { kind: "stix_reuse", label: "适合承接原始观察", from: "stix_observed_data", to: "entry", sort: 7090 };
RELATE concept_node:stix_observed_data->concept_edge:e710->concept_node:physical_point_wired_port_a
  CONTENT { kind: "stix_reuse", label: "可记录观测快照", from: "stix_observed_data", to: "physical_point_wired_port_a", sort: 7100 };
RELATE concept_node:stix_sighting->concept_edge:e711->concept_node:physical_face_exposed
  CONTENT { kind: "stix_reuse", label: "可记录一次命中", from: "stix_sighting", to: "physical_face_exposed", sort: 7110 };
RELATE concept_node:stix_sighting->concept_edge:e712->concept_node:transport_point_tcp_443
  CONTENT { kind: "stix_reuse", label: "可记录一次命中", from: "stix_sighting", to: "transport_point_tcp_443", sort: 7120 };
RELATE concept_node:stix_note->concept_edge:e713->concept_node:grammar
  CONTENT { kind: "stix_reuse", label: "适合补充说明", from: "stix_note", to: "grammar", sort: 7130 };
RELATE concept_node:stix_opinion->concept_edge:e714->concept_node:boundary_business_not_application
  CONTENT { kind: "stix_reuse", label: "适合承接判断", from: "stix_opinion", to: "boundary_business_not_application", sort: 7140 };
RELATE concept_node:stix_report->concept_edge:e715->concept_node:governance
  CONTENT { kind: "stix_reuse", label: "适合承接结论输出", from: "stix_report", to: "governance", sort: 7150 };
RELATE concept_node:stix_grouping->concept_edge:e716->concept_node:application_face_resource_interaction
  CONTENT { kind: "stix_reuse", label: "适合组织一组对象", from: "stix_grouping", to: "application_face_resource_interaction", sort: 7160 };

RELATE concept_node:physical_attr_admin_state->concept_edge:e720->concept_node:attr_value_enabled
  CONTENT { kind: "example_value", label: "示例值", from: "physical_attr_admin_state", to: "attr_value_enabled", sort: 7200 };
RELATE concept_node:physical_attr_oper_state->concept_edge:e721->concept_node:attr_value_up
  CONTENT { kind: "example_value", label: "示例值", from: "physical_attr_oper_state", to: "attr_value_up", sort: 7210 };
RELATE concept_node:network_attr_reachability->concept_edge:e722->concept_node:attr_value_reachable
  CONTENT { kind: "example_value", label: "示例值", from: "network_attr_reachability", to: "attr_value_reachable", sort: 7220 };
RELATE concept_node:physical_attr_exposed->concept_edge:e723->concept_node:attr_value_true
  CONTENT { kind: "example_value", label: "示例值", from: "physical_attr_exposed", to: "attr_value_true", sort: 7230 };
RELATE concept_node:transport_attr_protection_mechanism->concept_edge:e724->concept_node:attr_value_tls13
  CONTENT { kind: "example_value", label: "示例值", from: "transport_attr_protection_mechanism", to: "attr_value_tls13", sort: 7240 };
RELATE concept_node:transport_attr_alpn->concept_edge:e725->concept_node:attr_value_h2_http11
  CONTENT { kind: "example_value", label: "示例值", from: "transport_attr_alpn", to: "attr_value_h2_http11", sort: 7250 };
RELATE concept_node:app_resource_attr_resource_identifier->concept_edge:e726->concept_node:attr_value_api_orders
  CONTENT { kind: "example_value", label: "示例值", from: "app_resource_attr_resource_identifier", to: "attr_value_api_orders", sort: 7260 };
RELATE concept_node:network_attr_network_type->concept_edge:e727->concept_node:attr_value_ipv4
  CONTENT { kind: "example_value", label: "示例值", from: "network_attr_network_type", to: "attr_value_ipv4", sort: 7270 };

RELATE concept_node:physical_point_wired_port_a->concept_edge:e728->concept_node:attr_value_enabled
  CONTENT { kind: "sample_value", label: "取值示例", from: "physical_point_wired_port_a", to: "attr_value_enabled", sort: 7280 };
RELATE concept_node:physical_point_wired_port_a->concept_edge:e729->concept_node:attr_value_up
  CONTENT { kind: "sample_value", label: "取值示例", from: "physical_point_wired_port_a", to: "attr_value_up", sort: 7290 };
RELATE concept_node:physical_point_wired_port_a->concept_edge:e730->concept_node:attr_value_true
  CONTENT { kind: "sample_value", label: "取值示例", from: "physical_point_wired_port_a", to: "attr_value_true", sort: 7300 };
RELATE concept_node:network_point_net_eth0_v4->concept_edge:e731->concept_node:attr_value_ipv4
  CONTENT { kind: "sample_value", label: "取值示例", from: "network_point_net_eth0_v4", to: "attr_value_ipv4", sort: 7310 };
RELATE concept_node:network_point_net_eth0_v4->concept_edge:e732->concept_node:attr_value_reachable
  CONTENT { kind: "sample_value", label: "取值示例", from: "network_point_net_eth0_v4", to: "attr_value_reachable", sort: 7320 };
RELATE concept_node:transport_point_tcp_443->concept_edge:e733->concept_node:attr_value_tls13
  CONTENT { kind: "sample_value", label: "取值示例", from: "transport_point_tcp_443", to: "attr_value_tls13", sort: 7330 };
RELATE concept_node:transport_point_tcp_443->concept_edge:e734->concept_node:attr_value_h2_http11
  CONTENT { kind: "sample_value", label: "取值示例", from: "transport_point_tcp_443", to: "attr_value_h2_http11", sort: 7340 };
RELATE concept_node:application_point_api_orders_list->concept_edge:e735->concept_node:attr_value_api_orders
  CONTENT { kind: "sample_value", label: "取值示例", from: "application_point_api_orders_list", to: "attr_value_api_orders", sort: 7350 };

RELATE concept_node:stix_observed_data->concept_edge:e740->concept_node:stix_sample_observed_port_a
  CONTENT { kind: "stix_sample", label: "样本", from: "stix_observed_data", to: "stix_sample_observed_port_a", sort: 7400 };
RELATE concept_node:stix_sample_observed_port_a->concept_edge:e741->concept_node:physical_point_wired_port_a
  CONTENT { kind: "observes", label: "观察对象", from: "stix_sample_observed_port_a", to: "physical_point_wired_port_a", sort: 7410 };
RELATE concept_node:stix_sample_observed_port_a->concept_edge:e742->concept_node:attr_value_enabled
  CONTENT { kind: "records_value", label: "记录取值", from: "stix_sample_observed_port_a", to: "attr_value_enabled", sort: 7420 };
RELATE concept_node:stix_sample_observed_port_a->concept_edge:e743->concept_node:attr_value_up
  CONTENT { kind: "records_value", label: "记录取值", from: "stix_sample_observed_port_a", to: "attr_value_up", sort: 7430 };
RELATE concept_node:stix_sample_observed_port_a->concept_edge:e744->concept_node:attr_value_true
  CONTENT { kind: "records_value", label: "记录取值", from: "stix_sample_observed_port_a", to: "attr_value_true", sort: 7440 };

RELATE concept_node:stix_sighting->concept_edge:e745->concept_node:stix_sample_sighting_tcp443
  CONTENT { kind: "stix_sample", label: "样本", from: "stix_sighting", to: "stix_sample_sighting_tcp443", sort: 7450 };
RELATE concept_node:stix_sample_sighting_tcp443->concept_edge:e746->concept_node:transport_point_tcp_443
  CONTENT { kind: "sights", label: "命中对象", from: "stix_sample_sighting_tcp443", to: "transport_point_tcp_443", sort: 7460 };
RELATE concept_node:stix_sample_sighting_tcp443->concept_edge:e747->concept_node:transport_face_exposed
  CONTENT { kind: "supports_exposure", label: "支持暴露判断", from: "stix_sample_sighting_tcp443", to: "transport_face_exposed", sort: 7470 };
