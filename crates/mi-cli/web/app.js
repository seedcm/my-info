"use strict";

(function () {
  var PANEL_META = {
    overview: { title: "Overview", subtitle: "A live snapshot of this machine", sections: ["system", "cpu", "memory", "gpu", "disk", "network", "battery", "problem", "health"] },
    system: { title: "System", subtitle: "Operating system, firmware and board", sections: ["system"] },
    cpu: { title: "CPU", subtitle: "Processor model, topology and utilisation", sections: ["cpu"] },
    memory: { title: "Memory", subtitle: "RAM, swap and installed modules", sections: ["memory"] },
    gpu: { title: "GPU", subtitle: "Graphics adapters and drivers", sections: ["gpu"] },
    disk: { title: "Disks", subtitle: "Block devices, mounts and free space", sections: ["disk"] },
    network: { title: "Network", subtitle: "Interfaces, addresses and traffic", sections: ["network"] },
    display: { title: "Displays", subtitle: "Connectors, monitors and modes", sections: ["display"] },
    sensor: { title: "Sensors", subtitle: "Temperatures, fans, voltages and power", sections: ["sensor"] },
    battery: { title: "Battery", subtitle: "AC state and battery health", sections: ["battery"] },
    device: { title: "Devices", subtitle: "PCI, USB, platform and unknown hardware", sections: ["device"] },
    driver: { title: "Drivers", subtitle: "Kernel modules and bound drivers", sections: ["driver"] },
    app: { title: "Applications", subtitle: "Processes, windows and live application activity", sections: ["app"] },
    problem: { title: "Problems", subtitle: "Unbound, unknown, faulty or hot hardware", sections: ["problem", "health"] },
    health: { title: "Health", subtitle: "Aggregated checks", sections: ["health"] }
  };

  var UI_ZH = {
    "Overview": "总览", "System": "系统", "CPU": "处理器", "Memory": "内存",
    "GPUs": "显卡", "GPU": "显卡", "Disks": "磁盘", "Disk": "磁盘",
    "Network": "网络", "Displays": "显示", "Sensors": "传感器", "Battery": "电池",
    "Devices": "设备", "Drivers": "驱动", "Apps": "应用", "Applications": "应用与进程",
    "Problems": "问题", "Health": "健康", "Processes": "进程", "Windows": "窗口",
    "A live snapshot of this machine": "本机实时概览",
    "Operating system, firmware and board": "操作系统、固件与主板",
    "Processor model, topology and utilisation": "处理器型号、拓扑与使用率",
    "RAM, swap and installed modules": "内存、交换空间与内存条",
    "Graphics adapters and drivers": "显卡与驱动",
    "Block devices, mounts and free space": "块设备、挂载点与可用空间",
    "Interfaces, addresses and traffic": "网卡、地址与流量",
    "Connectors, monitors and modes": "接口、显示器与模式",
    "Temperatures, fans, voltages and power": "温度、风扇、电压与功率",
    "AC state and battery health": "交流电源与电池健康",
    "PCI, USB, platform and unknown hardware": "PCI、USB、平台与未知硬件",
    "Kernel modules and bound drivers": "内核模块与已绑定驱动",
    "Processes, windows and live application activity": "进程、窗口与应用实时活动",
    "Unbound, unknown, faulty or hot hardware": "未绑定、未知、故障或过热硬件",
    "Aggregated checks": "汇总检查",
    "Health": "健康", "Status": "状态", "Overall": "总体", "Findings": "发现",
    "Critical": "严重", "Warnings": "警告", "Checks": "检查项",
    "Host": "主机", "OS": "操作系统", "Kernel": "内核", "Uptime": "运行时间",
    "Model": "型号", "Vendor": "厂商", "Cores": "核心", "Sockets": "插槽",
    "Max": "最大频率", "Usage": "使用率", "Current load": "当前负载",
    "Physical": "物理", "Logical": "逻辑", "Memory": "内存", "Used": "已用",
    "Available": "可用", "Swap": "交换空间", "AC": "交流电", "Charge": "电量",
    "Power": "功率", "Voltage": "电压", "Cycles": "循环次数", "Technology": "技术",
    "Manufacturer": "制造商", "Serial": "序列号", "Size": "大小", "Type": "类型",
    "Transport": "传输", "Mounts": "挂载点", "Mount": "挂载点", "Free": "可用",
    "Total": "总计", "Interface": "接口", "State": "状态", "Speed": "速率",
    "IPv4": "IPv4", "IPv6": "IPv6", "MAC": "MAC", "RX": "接收", "TX": "发送",
    "Quality": "质量", "Signal": "信号", "Noise": "噪声", "Driver": "驱动",
    "Version": "版本", "Resolution": "分辨率", "Refresh": "刷新率", "Temp": "温度",
    "Util": "利用率", "VRAM": "显存", "Connector": "接口", "Chip": "芯片",
    "Sensor": "传感器", "Value": "数值", "Kind": "类型", "Bus": "总线",
    "Device": "设备", "IDs": "标识", "Error": "错误", "Address": "地址",
    "Severity": "级别", "Code": "代码", "Problem": "问题", "Detail": "详情",
    "Check": "检查项", "Summary": "摘要", "Process": "进程", "Application": "应用",
    "Threads": "线程", "Started": "启动时间", "Command": "命令", "PID": "PID",
    "Title": "标题", "Workspace": "工作区", "Monitor": "显示器", "Geometry": "几何位置",
    "Focused": "焦点", "CPU": "处理器", "Architecture": "架构",
    "Max frequency": "最大频率", "Load average": "平均负载", "Features": "特性",
    "Microcode": "微码", "Caches": "缓存", "Logical processors": "逻辑处理器",
    "Core": "核心", "Package": "封装", "MHz": "兆赫", "Online": "在线",
    "Utilisation": "使用率", "Open window": "打开窗口", "Summary": "摘要",
    "API token required": "需要 API token",
    "This server requires an API token. Enter the token printed when it started.": "此服务器需要 API token；请输入启动时打印的 token。",
    "Connect": "连接",
    "privacy: standard": "隐私: 标准",
    "privacy: strict": "隐私: 严格", "privacy: revealed": "隐私: 已显示"
  };

  function uiLabel(text) {
    var lang = state.lang || "both";
    if (lang === "en" || text === undefined || text === null) {
      return text;
    }
    var key = String(text);
    var suffix = "";
    var match = key.match(/^(.*?)(\s*\([^)]*\))$/);
    if (match && UI_ZH[match[1]]) {
      key = match[1];
      suffix = match[2];
    }
    var chinese = UI_ZH[key];
    if (!chinese) {
      return text;
    }
    return lang === "zh" ? chinese + suffix : chinese + " / " + key + suffix;
  }

  var state = {
    panel: "overview",
    mode: "dashboard",
    refresh: 2,
    timer: null,
    token: "",
    theme: "auto",
    lastReport: null,
    lastProblems: 0,
    lang: "both",
    loading: false,
    sequence: 0,
    deviceRows: []
  };

  var els = {};

  function byId(id) {
    return document.getElementById(id);
  }

  function el(tag, className, text) {
    var node = document.createElement(tag);
    if (className) {
      node.className = className;
    }
    if (text !== undefined && text !== null) {
      node.textContent = String(text);
    }
    return node;
  }

  function append(parent, child) {
    parent.appendChild(child);
    return child;
  }

  function valueText(value, fallback) {
    if (value === undefined || value === null || value === "") {
      return fallback === undefined ? "—" : fallback;
    }
    return String(value);
  }

  function firstDefined() {
    for (var i = 0; i < arguments.length; i += 1) {
      if (arguments[i] !== undefined && arguments[i] !== null && arguments[i] !== "") {
        return arguments[i];
      }
    }
    return undefined;
  }

  function fmtBytes(value) {
    if (value === undefined || value === null) {
      return "—";
    }
    var number = Number(value);
    if (!isFinite(number) || number < 0) {
      return "—";
    }
    var units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    var index = 0;
    while (number >= 1024 && index < units.length - 1) {
      number = number / 1024;
      index += 1;
    }
    var digits = index === 0 ? 0 : number >= 100 ? 0 : number >= 10 ? 1 : 2;
    return number.toFixed(digits) + " " + units[index];
  }

  function fmtPct(value, digits) {
    if (value === undefined || value === null) {
      return "—";
    }
    var number = Number(value);
    if (!isFinite(number)) {
      return "—";
    }
    return number.toFixed(digits === undefined ? 1 : digits) + "%";
  }

  function fmtNumber(value) {
    if (value === undefined || value === null) {
      return "—";
    }
    return String(value);
  }

  function fmtUptime(seconds) {
    if (seconds === undefined || seconds === null) {
      return "—";
    }
    var total = Math.max(0, Number(seconds));
    var days = Math.floor(total / 86400);
    var hours = Math.floor((total % 86400) / 3600);
    var minutes = Math.floor((total % 3600) / 60);
    if (days > 0) {
      return days + "d " + hours + "h";
    }
    if (hours > 0) {
      return hours + "h " + minutes + "m";
    }
    if (minutes > 0) {
      return minutes + "m";
    }
    return Math.floor(total) + "s";
  }

  function fmtTemp(value) {
    if (value === undefined || value === null) {
      return "—";
    }
    return Number(value).toFixed(1) + " °C";
  }

  function fmtClock(value) {
    if (!value) {
      return "";
    }
    return String(value).replace("T", " ").replace("Z", " UTC");
  }

  function titleCase(value) {
    return String(value).replace(/(^|[^a-zA-Z])([a-z])/g, function (match, prefix, letter) {
      return prefix + letter.toUpperCase();
    });
  }

  function statusClass(value) {
    var text = String(value === undefined || value === null ? "" : value).toLowerCase();
    if (text === "critical" || text === "error" || text === "unhealthy" || text === "bad") {
      return "bad";
    }
    if (text === "warning" || text === "unbound" || text === "disabled" || text === "degraded" || text === "warm") {
      return "warn";
    }
    if (text === "ok" || text === "healthy" || text === "connected" || text === "up" || text === "enabled" || text === "full" || text === "charging") {
      return "good";
    }
    if (text === "info") {
      return "info";
    }
    return "";
  }

  function chip(value) {
    return el("span", "chip " + statusClass(value), valueText(value));
  }

  function card(title, span) {
    var node = el("div", "card " + (span || "span-6"));
    if (title) {
      node.appendChild(el("h2", "", uiLabel(title)));
    }
    return node;
  }

  function empty(cardNode, text) {
    cardNode.appendChild(el("div", "empty", text));
    return cardNode;
  }

  function kv(cardNode, rows) {
    var list = el("dl", "kv");
    rows.forEach(function (row) {
      if (row[1] === undefined || row[1] === null || row[1] === "") {
        return;
      }
      list.appendChild(el("dt", "", uiLabel(row[0])));
      list.appendChild(el("dd", "", row[1]));
    });
    cardNode.appendChild(list);
    return cardNode;
  }

  function metric(cardNode, value, label) {
    var row = el("div", "metric");
    row.appendChild(el("span", "big", valueText(value)));
    if (label) {
      row.appendChild(el("span", "unit", uiLabel(label)));
    }
    cardNode.appendChild(row);
    return cardNode;
  }

  function bar(percent, extraClass) {
    var wrapper = el("div", "bar" + (extraClass ? " " + extraClass : ""));
    var fill = el("span");
    var safe = Math.max(0, Math.min(100, Number(percent) || 0));
    fill.style.width = safe + "%";
    wrapper.appendChild(fill);
    return wrapper;
  }

  function barBlock(cardNode, label, percent, note, goodWhenHigh) {
    var head = el("div", "bar-label");
    head.appendChild(el("span", "", uiLabel(label)));
    head.appendChild(el("span", "", note === undefined ? fmtPct(percent) : note));
    cardNode.appendChild(head);
    var cls = "";
    if (goodWhenHigh) {
      cls = percent <= 10 ? "bad" : percent <= 25 ? "warn" : percent >= 50 ? "good" : "";
    } else {
      cls = percent >= 90 ? "bad" : percent >= 75 ? "warn" : "";
    }
    cardNode.appendChild(bar(percent, cls));
  }

  function table(columns, rows, options) {
    var wrap = el("div", "table-wrap");
    var tableNode = el("table");
    var thead = el("thead");
    var headRow = el("tr");
    columns.forEach(function (column) {
      headRow.appendChild(el("th", "", uiLabel(column)));
    });
    thead.appendChild(headRow);
    tableNode.appendChild(thead);
    var tbody = el("tbody");
    rows.forEach(function (row) {
      var tr = el("tr");
      row.forEach(function (cell) {
        var td = el("td");
        if (cell instanceof Node) {
          td.appendChild(cell);
        } else {
          td.textContent = valueText(cell);
        }
        tr.appendChild(td);
      });
      tbody.appendChild(tr);
    });
    tableNode.appendChild(tbody);
    wrap.appendChild(tableNode);
    if (options && options.empty) {
      return rows.length ? wrap : empty(el("div", "card"), options.empty);
    }
    return wrap;
  }

  function sectionHeading(title, subtitle) {
    var wrap = el("div", "section-title");
    var left = el("div");
    left.appendChild(el("h1", "", uiLabel(title)));
    if (subtitle) {
      left.appendChild(el("p", "", uiLabel(subtitle)));
    }
    wrap.appendChild(left);
    if (state.mode !== "window") {
      var actions = el("div");
      var open = el("button", "button", uiLabel("Open window"));
      open.type = "button";
      open.addEventListener("click", function () {
        openWindow(state.panel);
      });
      actions.appendChild(open);
      wrap.appendChild(actions);
    }
    return wrap;
  }

  function setStatus(kind, text) {
    if (!els.status) {
      return;
    }
    els.status.className = "status " + kind;
    els.statusText.textContent = text;
  }

  function showError(message) {
    els.error.textContent = message;
    els.error.classList.remove("hidden");
  }

  function hideError() {
    els.error.classList.add("hidden");
  }

  function apiUrl(sections, level) {
    var query = new URLSearchParams();
    query.set("sections", sections.join(","));
    query.set("level", level || "normal");
    query.set("compact", "1");
    var page = new URLSearchParams(window.location.search);
    ["pid", "process", "window", "application"].forEach(function (name) {
      var value = page.get(name);
      if (value) {
        query.set(name, value);
      }
    });
    return "/api/v1/report?" + query.toString();
  }

  function fetchReport(sections, level) {
    var headers = {};
    if (state.token) {
      headers["X-API-Token"] = state.token;
    }
    return fetch(apiUrl(sections, level), { headers: headers, cache: "no-store" }).then(function (response) {
      if (response.status === 401) {
        showTokenDialog();
        throw new Error("API token required");
      }
      return response.json().then(function (body) {
        if (!response.ok) {
          throw new Error(body && body.error ? body.error : "HTTP " + response.status);
        }
        return body;
      });
    });
  }

  function schedule() {
    if (state.timer) {
      clearTimeout(state.timer);
      state.timer = null;
    }
    if (state.refresh > 0 && document.visibilityState === "visible") {
      state.timer = setTimeout(function () {
        load(state.panel);
      }, state.refresh * 1000);
    }
  }

  function load(panel) {
    var sequence = ++state.sequence;
    var meta = PANEL_META[panel];
    if (!meta) {
      panel = "overview";
      meta = PANEL_META.overview;
    }
    state.panel = panel;
    state.loading = true;
    setStatus("loading", "updating");
    if (state.timer) {
      clearTimeout(state.timer);
      state.timer = null;
    }
    fetchReport(meta.sections, "normal")
      .then(function (report) {
        if (sequence !== state.sequence) {
          return;
        }
        state.lastReport = report;
        if (report.problems) {
          state.lastProblems = report.problems.length;
        }
        render(report);
        updateMeta(report);
        updateProblemBadge(report);
        hideError();
        setStatus("ok", "updated " + new Date().toLocaleTimeString());
      })
      .catch(function (error) {
        if (sequence !== state.sequence) {
          return;
        }
        showError(error && error.message ? error.message : "Could not load data");
        setStatus("error", "error");
      })
      .then(function () {
        state.loading = false;
        if (sequence === state.sequence) {
          schedule();
        }
      });
  }

  function render(report) {
    els.content.textContent = "";
    var panel = state.panel;
    if (panel === "overview") {
      renderOverview(report);
    } else if (panel === "system") {
      renderSystem(report);
    } else if (panel === "cpu") {
      renderCpu(report);
    } else if (panel === "memory") {
      renderMemory(report);
    } else if (panel === "gpu") {
      renderGpu(report);
    } else if (panel === "disk") {
      renderDisk(report);
    } else if (panel === "network") {
      renderNetwork(report);
    } else if (panel === "display") {
      renderDisplay(report);
    } else if (panel === "sensor") {
      renderSensor(report);
    } else if (panel === "battery") {
      renderBattery(report);
    } else if (panel === "device") {
      renderDevice(report);
    } else if (panel === "driver") {
      renderDriver(report);
    } else if (panel === "app") {
      renderApp(report);
    } else if (panel === "problem") {
      renderProblem(report);
    } else if (panel === "health") {
      renderHealth(report);
    }
  }

  function updateMeta(report) {
    var platform = report.platform || {};
    var generated = report.generated_at ? fmtClock(report.generated_at) : "";
    els.footerMeta.textContent = generated + " · " + valueText(platform.family) + " " + valueText(platform.arch) + " · " + uiLabel("privacy: " + valueText(report.privacy));
  }

  function updateProblemBadge(report) {
    var count = state.lastProblems;
    if (report.problems) {
      count = report.problems.length;
      state.lastProblems = count;
    }
    var badge = byId("problem-count");
    if (!badge) {
      return;
    }
    if (count > 0) {
      badge.textContent = String(count);
      badge.classList.remove("hidden");
    } else {
      badge.classList.add("hidden");
    }
  }

  function renderOverview(report) {
    els.content.appendChild(sectionHeading("Overview", "A live snapshot of this machine"));
    var grid = el("div", "grid");
    var system = report.system || {};
    var cpu = report.cpu || {};
    var memory = report.memory || {};
    var health = report.health || {};
    var problems = report.problems || [];

    var healthCard = card("Health", "span-4");
    metric(healthCard, valueText(health.status, "unknown"), health.criticals ? health.criticals + " critical" : "no critical");
    var counts = el("div", "inline-kv");
    counts.appendChild(el("span", "", "Warnings "));
    counts.appendChild(el("strong", "", String(health.warnings || 0)));
    counts.appendChild(el("span", "", "Findings "));
    counts.appendChild(el("strong", "", String(health.issues || 0)));
    healthCard.appendChild(counts);
    if (problems.length) {
      var top = el("ul", "list");
      problems.slice(0, 3).forEach(function (problem) {
        var item = el("li", "list-item");
        var title = el("div", "title");
        title.appendChild(chip(problem.severity));
        title.appendChild(el("span", "", problem.title));
        item.appendChild(title);
        top.appendChild(item);
      });
      healthCard.appendChild(top);
    } else {
      healthCard.appendChild(el("p", "muted", "No problems detected."));
    }
    grid.appendChild(healthCard);

    var systemCard = card("System", "span-4");
    kv(systemCard, [
      ["Host", system.hostname],
      ["OS", system.name],
      ["Version", system.version],
      ["Kernel", system.kernel],
      ["Uptime", system.uptime_seconds === undefined ? "" : fmtUptime(system.uptime_seconds)],
      ["Virtualization", system.virtualization]
    ]);
    grid.appendChild(systemCard);

    var cpuCard = card("CPU", "span-4");
    metric(cpuCard, cpu.usage_percent === undefined ? "—" : fmtPct(cpu.usage_percent, 0), "usage");
    barBlock(cpuCard, "Current load", cpu.usage_percent || 0);
    kv(cpuCard, [
      ["Model", cpu.model],
      ["Cores", cpu.physical_cores === undefined ? "" : cpu.physical_cores + " physical / " + cpu.logical_cores + " logical"],
      ["Sockets", cpu.sockets],
      ["Max", cpu.max_mhz === undefined ? "" : cpu.max_mhz + " MHz"]
    ]);
    grid.appendChild(cpuCard);

    var memoryCard = card("Memory", "span-4");
    var usedPercent = memory.percent_used || 0;
    metric(memoryCard, fmtBytes(memory.used_bytes), "of " + fmtBytes(memory.total_bytes));
    barBlock(memoryCard, "Used", usedPercent);
    kv(memoryCard, [
      ["Available", fmtBytes(memory.available_bytes)],
      ["Swap", fmtBytes(memory.swap_used_bytes) + " / " + fmtBytes(memory.swap_total_bytes)]
    ]);
    grid.appendChild(memoryCard);

    var gpuCard = card("GPU", "span-4");
    if (!report.gpus || !report.gpus.length) {
      empty(gpuCard, "No GPU reported.");
    } else {
      report.gpus.forEach(function (gpu) {
        var row = el("div", "list-item");
        var title = el("div", "title");
        title.appendChild(el("strong", "", valueText(gpu.model, "Unknown GPU")));
        title.appendChild(chip(gpu.status || "ok"));
        row.appendChild(title);
        row.appendChild(el("div", "meta", valueText(gpu.vendor) + " · " + valueText(gpu.driver, "no driver")));
        if (gpu.memory_total_bytes) {
          row.appendChild(barBlock(el("div"), "VRAM", gpu.memory_used_bytes ? (gpu.memory_used_bytes / gpu.memory_total_bytes) * 100 : 0, fmtBytes(gpu.memory_used_bytes) + " / " + fmtBytes(gpu.memory_total_bytes)));
        }
        gpuCard.appendChild(row);
      });
    }
    grid.appendChild(gpuCard);

    var battery = report.battery;
    if (battery) {
      var batteryCard = card("Battery", "span-4");
      kv(batteryCard, [["AC", battery.ac_online === undefined ? "" : battery.ac_online ? "connected" : "disconnected"]]);
      (battery.devices || []).forEach(function (device) {
        barBlock(batteryCard, valueText(device.name, "Battery"), device.capacity_percent || 0, fmtPct(device.capacity_percent, 0), true);
        if (device.status) {
          batteryCard.appendChild(chip(device.status));
        }
      });
      grid.appendChild(batteryCard);
    }

    var diskCard = card("Disks", "span-6");
    var disks = report.disks || [];
    if (!disks.length) {
      empty(diskCard, "No disks reported.");
    } else {
      disks.slice(0, 6).forEach(function (disk) {
        var mounts = disk.mountpoints || [];
        if (!mounts.length) {
          diskCard.appendChild(el("div", "meta", valueText(disk.name) + " · " + fmtBytes(disk.size_bytes)));
          return;
        }
        mounts.slice(0, 3).forEach(function (mount) {
          barBlock(diskCard, valueText(mount.mount_point) + " · " + valueText(disk.name), mount.percent_used || 0, fmtPct(mount.percent_used, 0));
        });
      });
    }
    grid.appendChild(diskCard);

    var networkCard = card("Network", "span-6");
    var networks = report.networks || [];
    if (!networks.length) {
      empty(networkCard, "No network interfaces reported.");
    } else {
      networks.slice(0, 6).forEach(function (network) {
        var row = el("div", "list-item");
        var title = el("div", "title");
        title.appendChild(el("strong", "", valueText(network.name)));
        title.appendChild(chip(network.state));
        row.appendChild(title);
        row.appendChild(el("div", "meta", valueText(network.kind) + " · " + valueText((network.ipv4 || []).join(", "), "no IPv4") + " · " + valueText(network.mac)));
        networkCard.appendChild(row);
      });
    }
    grid.appendChild(networkCard);

    els.content.appendChild(grid);
  }

  function renderSystem(report) {
    var system = report.system || {};
    els.content.appendChild(sectionHeading("System", "Operating system, firmware and board"));
    var grid = el("div", "grid");
    var main = card("Operating system", "span-6");
    kv(main, [
      ["Hostname", system.hostname],
      ["Name", system.name],
      ["Version", system.version],
      ["Kernel", system.kernel],
      ["Uptime", system.uptime_seconds === undefined ? "" : fmtUptime(system.uptime_seconds)],
      ["Boot time", fmtClock(system.boot_time)],
      ["Virtualization", system.virtualization],
      ["Timezone", system.timezone],
      ["Architecture", report.platform && report.platform.arch]
    ]);
    grid.appendChild(main);

    var firmware = system.firmware || {};
    var board = system.board || {};
    var hardware = card("Firmware and board", "span-6");
    kv(hardware, [
      ["Firmware", [firmware.kind, firmware.vendor, firmware.version, firmware.date].filter(Boolean).join(" · ")],
      ["Board", [board.vendor, board.name, board.version].filter(Boolean).join(" · ")],
      ["Chassis", system.chassis],
      ["Backend", report.platform && report.platform.backend]
    ]);
    grid.appendChild(hardware);

    if (report.notes && report.notes.length) {
      var notes = card("Notes", "span-12");
      var list = el("ul", "list");
      report.notes.forEach(function (note) {
        list.appendChild(el("li", "list-item", note));
      });
      notes.appendChild(list);
      grid.appendChild(notes);
    }
    els.content.appendChild(grid);
  }

  function renderCpu(report) {
    var cpu = report.cpu || {};
    els.content.appendChild(sectionHeading("CPU", "Processor model, topology and utilisation"));
    var grid = el("div", "grid");
    var summary = card("Summary", "span-12");
    metric(summary, cpu.usage_percent === undefined ? "—" : fmtPct(cpu.usage_percent, 1), "current utilisation");
    barBlock(summary, "Utilisation", cpu.usage_percent || 0);
    kv(summary, [
      ["Model", cpu.model],
      ["Vendor", cpu.vendor],
      ["Architecture", cpu.architecture],
      ["Cores", cpu.physical_cores === undefined ? "" : cpu.physical_cores + " physical / " + cpu.logical_cores + " logical"],
      ["Sockets", cpu.sockets],
      ["Max frequency", cpu.max_mhz === undefined ? "" : cpu.max_mhz + " MHz"],
      ["Load average", (cpu.load_average || []).map(function (value) { return Number(value).toFixed(2); }).join(" / ")],
      ["Features", (cpu.features || []).join(" ")],
      ["Microcode", cpu.microcode]
    ]);
    grid.appendChild(summary);

    if (cpu.cache && cpu.cache.length) {
      var caches = card("Caches", "span-4");
      var list = el("ul", "list");
      cpu.cache.forEach(function (cache) {
        list.appendChild(el("li", "list-item", "L" + valueText(cache.level) + " " + valueText(cache.kind) + " · " + fmtBytes(cache.size_bytes)));
      });
      caches.appendChild(list);
      grid.appendChild(caches);
    }

    if (cpu.cores && cpu.cores.length) {
      var cores = card("Logical processors", "span-8");
      var rows = cpu.cores.slice(0, 128).map(function (core) {
        return [core.id, valueText(core.core_id), valueText(core.package_id), valueText(core.current_mhz, "—"), core.online ? "yes" : "no"];
      });
      cores.appendChild(table(["CPU", "Core", "Package", "MHz", "Online"], rows));
      grid.appendChild(cores);
    }
    els.content.appendChild(grid);
  }

  function renderMemory(report) {
    var memory = report.memory || {};
    els.content.appendChild(sectionHeading("Memory", "RAM, swap and installed modules"));
    var grid = el("div", "grid");
    var summary = card("Usage", "span-12");
    metric(summary, fmtBytes(memory.used_bytes), "of " + fmtBytes(memory.total_bytes));
    barBlock(summary, "Used", memory.percent_used || 0);
    kv(summary, [
      ["Available", fmtBytes(memory.available_bytes)],
      ["Free", fmtBytes(memory.free_bytes)],
      ["Cached", fmtBytes(memory.cached_bytes)],
      ["Buffers", fmtBytes(memory.buffers_bytes)],
      ["Swap", fmtBytes(memory.swap_used_bytes) + " used / " + fmtBytes(memory.swap_total_bytes) + " total"]
    ]);
    grid.appendChild(summary);

    if (memory.modules && memory.modules.length) {
      var modules = card("Modules", "span-12");
      modules.appendChild(table(
        ["Locator", "Size", "Speed", "Manufacturer", "Type"],
        memory.modules.map(function (module) {
          return [valueText(module.locator), fmtBytes(module.size_bytes), valueText(module.speed_mt_s, "—") + (module.speed_mt_s ? " MT/s" : ""), valueText(module.manufacturer), valueText(module.kind)];
        })
      ));
      grid.appendChild(modules);
    }

    if (memory.numa && memory.numa.length) {
      var numa = card("NUMA nodes", "span-12");
      numa.appendChild(table(
        ["Node", "Total", "Free", "CPUs"],
        memory.numa.map(function (node) {
          return [node.id, fmtBytes(node.total_bytes), fmtBytes(node.free_bytes), valueText(node.cpus)];
        })
      ));
      grid.appendChild(numa);
    }
    els.content.appendChild(grid);
  }

  function renderGpu(report) {
    els.content.appendChild(sectionHeading("GPU", "Graphics adapters and drivers"));
    var gpus = report.gpus || [];
    if (!gpus.length) {
      els.content.appendChild(empty(card("GPU"), "No graphics adapter reported."));
      return;
    }
    var grid = el("div", "grid");
    gpus.forEach(function (gpu) {
      var node = card(valueText(gpu.model, "Unknown GPU"), "span-6");
      kv(node, [
        ["Vendor", gpu.vendor],
        ["Status", gpu.status],
        ["Driver", gpu.driver],
        ["Version", gpu.driver_version],
        ["IDs", [gpu.vendor_id, gpu.device_id].filter(Boolean).join(":")],
        ["Resolution", gpu.resolution]
      ]);
      if (gpu.memory_total_bytes) {
        var percent = gpu.memory_used_bytes ? (gpu.memory_used_bytes / gpu.memory_total_bytes) * 100 : 0;
        barBlock(node, "VRAM", percent, fmtBytes(gpu.memory_used_bytes) + " / " + fmtBytes(gpu.memory_total_bytes));
      }
      if (gpu.utilization_percent !== undefined) {
        barBlock(node, "Utilisation", gpu.utilization_percent || 0);
      }
      if (gpu.temperature_c !== undefined) {
        barBlock(node, "Temperature", Math.max(0, Math.min(100, gpu.temperature_c)), fmtTemp(gpu.temperature_c));
      }
      grid.appendChild(node);
    });
    els.content.appendChild(grid);
  }

  function renderDisk(report) {
    els.content.appendChild(sectionHeading("Disks", "Block devices, mounts and free space"));
    var disks = report.disks || [];
    if (!disks.length) {
      els.content.appendChild(empty(card("Disks"), "No disks reported."));
      return;
    }
    var grid = el("div", "grid");
    disks.forEach(function (disk) {
      var node = card(valueText(disk.name), "span-6");
      kv(node, [
        ["Model", disk.model],
        ["Size", fmtBytes(disk.size_bytes)],
        ["Type", disk.kind],
        ["Transport", disk.transport],
        ["Health", disk.health],
        ["Serial", disk.serial]
      ]);
      (disk.mountpoints || []).forEach(function (mount) {
        barBlock(node, valueText(mount.mount_point) + " · " + valueText(mount.fs_type), mount.percent_used || 0, fmtPct(mount.percent_used, 0) + " · " + fmtBytes(mount.free_bytes) + " free");
      });
      grid.appendChild(node);
    });
    els.content.appendChild(grid);
  }

  function renderNetwork(report) {
    els.content.appendChild(sectionHeading("Network", "Interfaces, addresses and traffic"));
    var networks = report.networks || [];
    if (!networks.length) {
      els.content.appendChild(empty(card("Network"), "No network interfaces reported."));
      return;
    }
    var grid = el("div", "grid");
    networks.forEach(function (network) {
      var node = card(valueText(network.name), "span-6");
      var title = el("div", "list-item");
      var line = el("div", "title");
      line.appendChild(chip(network.state));
      line.appendChild(el("span", "muted", valueText(network.kind)));
      if (network.wireless) {
        line.appendChild(el("span", "muted", "signal " + valueText(network.wireless.signal_dbm) + " dBm"));
      }
      title.appendChild(line);
      node.appendChild(title);
      kv(node, [
        ["MAC", network.mac],
        ["Speed", network.speed_mbps === undefined ? "" : network.speed_mbps + " Mbps"],
        ["IPv4", (network.ipv4 || []).join(", ")],
        ["IPv6", (network.ipv6 || []).join(", ")],
        ["Gateway", (network.gateway || []).join(", ")],
        ["RX", fmtBytes(network.rx_bytes)],
        ["TX", fmtBytes(network.tx_bytes)],
        ["Errors", Number(network.rx_errors || 0) + Number(network.tx_errors || 0)]
      ]);
      grid.appendChild(node);
    });
    els.content.appendChild(grid);
  }

  function renderDisplay(report) {
    els.content.appendChild(sectionHeading("Displays", "Connectors, monitors and modes"));
    var displays = report.displays || [];
    if (!displays.length) {
      els.content.appendChild(empty(card("Displays"), "No displays reported."));
      return;
    }
    var node = card("Connectors", "span-12");
    node.appendChild(table(
      ["Connector", "Status", "Vendor", "Model", "Resolution", "Refresh", "Size"],
      displays.map(function (display) {
        return [
          display.connector,
          chip(display.status),
          valueText(display.manufacturer),
          valueText(display.model),
          valueText(display.resolution),
          display.refresh_hz ? display.refresh_hz.toFixed(1) + " Hz" : "—",
          display.width_cm && display.height_cm ? display.width_cm + " × " + display.height_cm + " cm" : "—"
        ];
      })
    ));
    els.content.appendChild(node);
  }

  function renderSensor(report) {
    els.content.appendChild(sectionHeading("Sensors", "Temperatures, fans, voltages and power"));
    var sensors = report.sensors || [];
    if (!sensors.length) {
      els.content.appendChild(empty(card("Sensors"), "No sensors reported."));
      return;
    }
    var node = card("Readings", "span-12");
    node.appendChild(table(
      ["Kind", "Chip", "Sensor", "Value", "Critical"],
      sensors.map(function (sensor) {
        var value = Number(sensor.value).toFixed(2) + " " + valueText(sensor.unit);
        var valueNode = el("span", sensor.kind === "temperature" && sensor.value >= 90 ? "error-text" : "", value);
        return [sensor.kind, valueText(sensor.chip), sensor.name, valueNode, sensor.crit === undefined ? "—" : Number(sensor.crit).toFixed(1) + " " + valueText(sensor.unit)];
      })
    ));
    els.content.appendChild(node);
  }

  function renderBattery(report) {
    els.content.appendChild(sectionHeading("Battery", "AC state and battery health"));
    var battery = report.battery;
    if (!battery) {
      els.content.appendChild(empty(card("Battery"), "No battery present."));
      return;
    }
    var grid = el("div", "grid");
    var ac = card("AC power", "span-4");
    metric(ac, battery.ac_online === undefined ? "unknown" : battery.ac_online ? "connected" : "disconnected");
    grid.appendChild(ac);
    (battery.devices || []).forEach(function (device) {
      var node = card(valueText(device.name, "Battery"), "span-8");
      metric(node, fmtPct(device.capacity_percent, 0), valueText(device.status));
      barBlock(node, "Charge", device.capacity_percent || 0, undefined, true);
      kv(node, [
        ["Health", device.health_percent === undefined ? "" : fmtPct(device.health_percent, 0)],
        ["Power", device.power_w === undefined ? "" : Number(device.power_w).toFixed(2) + " W"],
        ["Voltage", device.voltage_v === undefined ? "" : Number(device.voltage_v).toFixed(2) + " V"],
        ["Remaining", device.time_remaining_seconds === undefined ? "" : fmtUptime(device.time_remaining_seconds)],
        ["Cycles", device.cycle_count],
        ["Manufacturer", device.manufacturer],
        ["Model", device.model]
      ]);
      grid.appendChild(node);
    });
    els.content.appendChild(grid);
  }

  function renderDevice(report) {
    els.content.appendChild(sectionHeading("Devices", "PCI, USB, platform and unknown hardware"));
    var devices = report.devices || [];
    var cardNode = card("Inventory", "span-12");
    var filterRow = el("div", "filter-row");
    var input = el("input");
    input.type = "search";
    input.placeholder = "Filter by bus, name, ID, driver or status";
    input.setAttribute("aria-label", "Filter devices");
    var count = el("span", "muted", devices.length + " device(s)");
    filterRow.appendChild(input);
    filterRow.appendChild(count);
    cardNode.appendChild(filterRow);

    if (!devices.length) {
      empty(cardNode, "No devices reported.");
      els.content.appendChild(cardNode);
      return;
    }

    var wrap = el("div", "table-wrap");
    var tableNode = el("table");
    var thead = el("thead");
    var headRow = el("tr");
    ["Bus", "Address", "Device", "Driver", "Status"].forEach(function (title) {
      headRow.appendChild(el("th", "", title));
    });
    thead.appendChild(headRow);
    tableNode.appendChild(thead);
    var tbody = el("tbody");
    state.deviceRows = [];

    devices.forEach(function (device) {
      var tr = el("tr", "clickable");
      var bus = el("td", "", valueText(device.bus));
      var address = el("td", "mono", valueText(device.address || device.id));
      var name = el("td", "", valueText(device.name, "(unnamed)"));
      var driver = el("td", "", valueText(device.driver, "—"));
      var status = el("td");
      status.appendChild(chip(device.status || "unknown"));
      tr.appendChild(bus);
      tr.appendChild(address);
      tr.appendChild(name);
      tr.appendChild(driver);
      tr.appendChild(status);

      var detail = el("tr", "detail-row hidden");
      var detailCell = el("td");
      detailCell.colSpan = 5;
      var detailGrid = el("dl", "detail-grid");
      var rows = [
        ["ID", device.id],
        ["Vendor", device.vendor],
        ["Vendor ID", device.vendor_id],
        ["Device ID", device.device_id],
        ["Class", device.class],
        ["Class ID", device.class_id],
        ["Driver version", device.driver_version],
        ["Error", device.error],
        ["Serial", device.serial],
        ["Modalias", device.modalias]
      ];
      var properties = device.properties || {};
      Object.keys(properties).forEach(function (key) {
        rows.push([key, properties[key]]);
      });
      rows.forEach(function (row) {
        if (row[1] === undefined || row[1] === null || row[1] === "") {
          return;
        }
        detailGrid.appendChild(el("dt", "", row[0]));
        detailGrid.appendChild(el("dd", "", row[1]));
      });
      detailCell.appendChild(detailGrid);
      detail.appendChild(detailCell);

      var search = [device.bus, device.address, device.id, device.name, device.vendor, device.vendor_id, device.device_id, device.driver, device.driver_version, device.status, device.error].join(" ").toLowerCase();
      tr.addEventListener("click", function () {
        detail.classList.toggle("hidden");
      });
      state.deviceRows.push({ primary: tr, detail: detail, search: search });
      tbody.appendChild(tr);
      tbody.appendChild(detail);
    });

    tableNode.appendChild(tbody);
    wrap.appendChild(tableNode);
    cardNode.appendChild(wrap);
    input.addEventListener("input", function () {
      var needle = input.value.trim().toLowerCase();
      var shown = 0;
      state.deviceRows.forEach(function (row) {
        var match = !needle || row.search.indexOf(needle) !== -1;
        row.primary.classList.toggle("hidden", !match);
        row.detail.classList.add("hidden");
        if (match) {
          shown += 1;
        }
      });
      count.textContent = shown + " of " + devices.length + " device(s)";
    });
    els.content.appendChild(cardNode);
  }

  function renderDriver(report) {
    els.content.appendChild(sectionHeading("Drivers", "Kernel modules and bound drivers"));
    var drivers = report.drivers || [];
    var cardNode = card("Loaded drivers", "span-12");
    if (!drivers.length) {
      empty(cardNode, "No drivers reported.");
      els.content.appendChild(cardNode);
      return;
    }
    var filterRow = el("div", "filter-row");
    var input = el("input");
    input.type = "search";
    input.placeholder = "Filter drivers";
    input.setAttribute("aria-label", "Filter drivers");
    var count = el("span", "muted", drivers.length + " driver(s)");
    filterRow.appendChild(input);
    filterRow.appendChild(count);
    cardNode.appendChild(filterRow);

    var tbody = el("tbody");
    drivers.forEach(function (driver) {
      var tr = el("tr");
      tr.appendChild(el("td", "mono", valueText(driver.name)));
      tr.appendChild(el("td", "", valueText(driver.kind)));
      tr.appendChild(el("td", "", valueText(driver.version)));
      tr.appendChild(el("td", "", valueText(driver.vendor)));
      tr.appendChild(el("td", "", String(driver.devices)));
      tr.appendChild(el("td", "", driver.loaded ? "yes" : "no"));
      tr.dataset.search = [driver.name, driver.kind, driver.version, driver.vendor].join(" ").toLowerCase();
      tbody.appendChild(tr);
    });
    var tableNode = el("table");
    var thead = el("thead");
    var headRow = el("tr");
    ["Driver", "Kind", "Version", "Vendor", "Devices", "Loaded"].forEach(function (title) {
      headRow.appendChild(el("th", "", title));
    });
    thead.appendChild(headRow);
    tableNode.appendChild(thead);
    tableNode.appendChild(tbody);
    var wrap = el("div", "table-wrap");
    wrap.appendChild(tableNode);
    cardNode.appendChild(wrap);
    input.addEventListener("input", function () {
      var needle = input.value.trim().toLowerCase();
      var shown = 0;
      Array.prototype.forEach.call(tbody.children, function (row) {
        var match = !needle || row.dataset.search.indexOf(needle) !== -1;
        row.classList.toggle("hidden", !match);
        if (match) {
          shown += 1;
        }
      });
      count.textContent = shown + " of " + drivers.length + " driver(s)";
    });
    els.content.appendChild(cardNode);
  }

  function renderApp(report) {
    els.content.appendChild(sectionHeading("Applications", "Processes, windows and live application activity"));
    var processes = report.processes || [];
    var windows = report.windows || [];
    if (!processes.length && !windows.length) {
      els.content.appendChild(empty(card("Applications", "span-12"), "No matching process or window."));
      return;
    }
    var grid = el("div", "grid");
    var processCard = card("Processes (" + processes.length + ")", "span-12");
    var windowCard = card("Windows (" + windows.length + ")", "span-12");
    var filterRow = el("div", "filter-row");
    var input = el("input");
    input.type = "search";
    input.placeholder = "Filter processes and windows";
    input.setAttribute("aria-label", "Filter processes and windows");
    var count = el("span", "muted", (processes.length + windows.length) + " row(s)");
    filterRow.appendChild(input);
    filterRow.appendChild(count);
    processCard.appendChild(filterRow);

    if (processes.length) {
      processCard.appendChild(table(
        ["PID", "Process", "Application", "CPU", "Memory", "State", "Threads", "Windows", "Command"],
        processes.map(function (process) {
          return [
            process.pid,
            process.name,
            process.application || "—",
            process.cpu_percent === undefined ? "—" : process.cpu_percent.toFixed(1) + "%",
            fmtBytes(process.memory_bytes),
            process.state || "—",
            process.threads || "—",
            process.window_count || 0,
            process.command || "—"
          ];
        })
      ));
    } else {
      empty(processCard, "No matching process.");
    }
    if (windows.length) {
      windowCard.appendChild(table(
        ["Application", "Title", "PID", "Workspace", "Monitor", "Geometry", "Focused"],
        windows.map(function (window) {
          var geometry = "—";
          if (window.x !== undefined && window.y !== undefined && window.width !== undefined && window.height !== undefined) {
            geometry = window.x + "," + window.y + " " + window.width + "x" + window.height;
          }
          return [
            window.application || window.class || "—",
            window.title || "—",
            window.pid || "—",
            window.workspace || "—",
            window.monitor || "—",
            geometry,
            window.focused ? "yes" : "no"
          ];
        })
      ));
    } else {
      empty(windowCard, "No matching window.");
    }
    grid.appendChild(processCard);
    grid.appendChild(windowCard);
    els.content.appendChild(grid);

    input.addEventListener("input", function () {
      var needle = input.value.trim().toLowerCase();
      var shown = 0;
      var all = grid.querySelectorAll("tbody tr");
      Array.prototype.forEach.call(all, function (row) {
        var match = !needle || row.textContent.toLowerCase().indexOf(needle) !== -1;
        row.classList.toggle("hidden", !match);
        if (match) {
          shown += 1;
        }
      });
      count.textContent = shown + " row(s)";
    });
  }

  function renderProblem(report) {
    els.content.appendChild(sectionHeading("Problems", "Unbound, unknown, faulty or hot hardware"));
    var problems = report.problems || [];
    var cardNode = card("Findings", "span-12");
    if (!problems.length) {
      empty(cardNode, "No problems detected.");
      els.content.appendChild(cardNode);
      return;
    }
    var filterRow = el("div", "filter-row");
    var input = el("input");
    input.type = "search";
    input.placeholder = "Filter problems";
    input.setAttribute("aria-label", "Filter problems");
    var count = el("span", "muted", problems.length + " finding(s)");
    filterRow.appendChild(input);
    filterRow.appendChild(count);
    cardNode.appendChild(filterRow);
    var list = el("ul", "list");
    problems.forEach(function (problem) {
      var item = el("li", "list-item");
      var title = el("div", "title");
      title.appendChild(chip(problem.severity));
      title.appendChild(el("strong", "", valueText(problem.title)));
      title.appendChild(el("span", "meta", valueText(problem.code)));
      item.appendChild(title);
      if (problem.detail) {
        item.appendChild(el("div", "detail", problem.detail));
      }
      if (problem.device) {
        item.appendChild(el("div", "meta", problem.device));
      }
      if (problem.inspect && problem.inspect.length) {
        item.appendChild(el("div", "detail", "Inspect: " + problem.inspect.join("  ·  ")));
      } else {
        item.appendChild(el("div", "meta", "Inspect: mi explain " + problem.code));
      }
      item.dataset.search = [problem.code, problem.title, problem.detail, problem.device, problem.severity].join(" ").toLowerCase();
      list.appendChild(item);
    });
    cardNode.appendChild(list);
    input.addEventListener("input", function () {
      var needle = input.value.trim().toLowerCase();
      var shown = 0;
      Array.prototype.forEach.call(list.children, function (item) {
        var match = !needle || item.dataset.search.indexOf(needle) !== -1;
        item.classList.toggle("hidden", !match);
        if (match) {
          shown += 1;
        }
      });
      count.textContent = shown + " of " + problems.length + " finding(s)";
    });
    els.content.appendChild(cardNode);
  }

  function renderHealth(report) {
    els.content.appendChild(sectionHeading("Health", "Aggregated checks"));
    var health = report.health;
    if (!health) {
      els.content.appendChild(empty(card("Health"), "Health information is not available."));
      return;
    }
    var grid = el("div", "grid");
    var summary = card("Status", "span-4");
    metric(summary, valueText(health.status), "overall");
    kv(summary, [
      ["Critical", health.criticals],
      ["Warnings", health.warnings],
      ["Findings", health.issues]
    ]);
    grid.appendChild(summary);
    var checks = card("Checks", "span-8");
    checks.appendChild(table(
      ["Check", "Status", "Summary"],
      (health.checks || []).map(function (check) {
        return [check.code, chip(check.status), check.summary];
      })
    ));
    grid.appendChild(checks);
    els.content.appendChild(grid);
  }

  function openWindow(panel) {
    var meta = PANEL_META[panel] || PANEL_META.overview;
    var query = new URLSearchParams();
    query.set("panel", panel);
    query.set("mode", "window");
    query.set("refresh", String(state.refresh));
    query.set("title", "my-info · " + uiLabel(meta.title));
    if (state.lang) {
      query.set("lang", state.lang);
    }
    var url = location.pathname + "?" + query.toString();
    if (state.token) {
      url += "#token=" + encodeURIComponent(state.token);
    }
    var windowRef = window.open(url, "mi-" + panel, "width=560,height=860,menubar=no,toolbar=no");
    if (!windowRef) {
      showError("The window was blocked by the browser. Allow popups for this page.");
    }
  }

  function copyReport() {
    if (!state.lastReport) {
      showError("No data to copy yet.");
      return;
    }
    var text = JSON.stringify(state.lastReport, null, 2);
    var done = function () {
      setStatus("ok", "copied JSON");
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done).catch(function () {
        fallbackCopy(text);
      });
    } else {
      fallbackCopy(text);
    }
  }

  function fallbackCopy(text) {
    var area = document.createElement("textarea");
    area.value = text;
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    try {
      document.execCommand("copy");
      setStatus("ok", "copied JSON");
    } catch (error) {
      showError("Clipboard is unavailable.");
    }
    document.body.removeChild(area);
  }

  function showTokenDialog() {
    if (!els.tokenDialog) {
      return;
    }
    els.tokenDialog.classList.remove("hidden");
    if (els.tokenInput) {
      els.tokenInput.focus();
    }
  }

  function applyTheme(preference) {
    state.theme = preference;
    var effective = preference;
    if (preference === "auto") {
      effective = window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
    }
    document.documentElement.setAttribute("data-theme", effective);
    if (els.themeButton) {
      els.themeButton.textContent = preference === "auto" ? "◐" : preference === "light" ? "☀" : "☾";
      els.themeButton.title = "Theme: " + preference;
    }
    try {
      localStorage.setItem("mi-theme", preference);
    } catch (error) {
      // Storage can be disabled; ignore.
    }
  }

  function cycleTheme() {
    var order = ["auto", "light", "dark"];
    var index = order.indexOf(state.theme);
    applyTheme(order[(index + 1) % order.length]);
  }

  function updateRefreshButton() {
    if (!els.refreshButton) {
      return;
    }
    els.refreshButton.textContent = state.refresh > 0 ? state.refresh + "s" : "off";
    els.refreshButton.title = state.refresh > 0 ? "Refresh every " + state.refresh + " seconds" : "Auto refresh off";
  }

  function cycleRefresh() {
    var order = [1, 2, 5, 10, 0];
    var index = order.indexOf(state.refresh);
    state.refresh = order[(index + 1) % order.length];
    try {
      localStorage.setItem("mi-refresh", String(state.refresh));
    } catch (error) {
      // ignore
    }
    updateRefreshButton();
    updateUrl();
    schedule();
  }

  function updateUrl() {
    if (state.mode === "window") {
      return;
    }
    var query = new URLSearchParams(location.search);
    query.set("panel", state.panel);
    query.set("refresh", String(state.refresh));
    var url = location.pathname + "?" + query.toString();
    history.replaceState(null, "", url);
  }

  function selectPanel(panel) {
    if (!PANEL_META[panel]) {
      panel = "overview";
    }
    state.panel = panel;
    Array.prototype.forEach.call(document.querySelectorAll(".nav-item"), function (item) {
      item.classList.toggle("active", item.getAttribute("data-panel") === panel);
    });
    updateUrl();
    els.content.textContent = "";
    els.content.appendChild(el("div", "loading", "Collecting information…"));
    load(panel);
  }

  function initialize() {
    els.content = byId("content");
    els.error = byId("error");
    els.status = byId("status");
    els.statusText = byId("status-text");
    els.refreshButton = byId("refresh-button");
    els.themeButton = byId("theme-button");
    els.copyButton = byId("copy-button");
    els.footerMeta = byId("footer-meta");
    els.tokenDialog = byId("token-dialog");
    els.tokenForm = byId("token-form");
    els.tokenInput = byId("token-input");
    var modeBadge = byId("mode-badge");

    var params = new URLSearchParams(location.search);
    var hash = new URLSearchParams(location.hash.replace(/^#/, ""));
    var requestedLang = params.get("lang");
    if (requestedLang === "en" || requestedLang === "zh" || requestedLang === "both") {
      state.lang = requestedLang;
    }
    // The sidebar is static HTML; translate its text after selecting a language.
    Array.prototype.forEach.call(document.querySelectorAll("[data-panel]"), function (button) {
      var panel = button.getAttribute("data-panel");
      var meta = PANEL_META[panel];
      var spans = button.querySelectorAll("span");
      var label = spans.length > 1 ? spans[1] : null;
      if (meta && label) {
        label.textContent = uiLabel(meta.title);
      }
    });
    var dialogTitle = document.querySelector("#token-dialog h2");
    var dialogText = document.querySelector("#token-dialog p");
    var dialogButton = document.querySelector("#token-dialog button");
    if (dialogTitle) dialogTitle.textContent = uiLabel("API token required");
    if (dialogText) dialogText.textContent = uiLabel("This server requires an API token. Enter the token printed when it started.");
    if (dialogButton) dialogButton.textContent = uiLabel("Connect");
    var requestedPanel = params.get("panel");
    if (requestedPanel && PANEL_META[requestedPanel]) {
      state.panel = requestedPanel;
    }
    state.mode = params.get("mode") === "window" ? "window" : "dashboard";
    var refreshValue = params.get("refresh");
    var storedRefresh = null;
    try {
      storedRefresh = localStorage.getItem("mi-refresh");
    } catch (error) {
      storedRefresh = null;
    }
    var refreshSource = refreshValue !== null ? refreshValue : storedRefresh;
    if (refreshSource !== null && refreshSource !== "" && isFinite(Number(refreshSource))) {
      state.refresh = Math.max(0, Math.min(3600, Math.floor(Number(refreshSource))));
    }
    state.token = hash.get("token") || "";
    if (state.token) {
      try {
        sessionStorage.setItem("mi-token", state.token);
      } catch (error) {
        // ignore
      }
      history.replaceState(null, "", location.pathname + location.search);
    } else {
      try {
        state.token = sessionStorage.getItem("mi-token") || "";
      } catch (error) {
        state.token = "";
      }
    }

    if (state.mode === "window") {
      document.body.classList.add("window-mode");
      if (modeBadge) {
        modeBadge.classList.remove("hidden");
      }
      var customTitle = params.get("title");
      document.title = customTitle || "my-info · " + uiLabel(PANEL_META[state.panel].title);
    } else {
      document.title = "my-info";
    }

    var storedTheme = "auto";
    try {
      storedTheme = localStorage.getItem("mi-theme") || "auto";
    } catch (error) {
      storedTheme = "auto";
    }
    applyTheme(storedTheme);

    Array.prototype.forEach.call(document.querySelectorAll(".nav-item"), function (item) {
      item.addEventListener("click", function () {
        selectPanel(item.getAttribute("data-panel"));
      });
    });

    if (els.refreshButton) {
      els.refreshButton.addEventListener("click", cycleRefresh);
    }
    if (els.themeButton) {
      els.themeButton.addEventListener("click", cycleTheme);
    }
    if (els.copyButton) {
      els.copyButton.addEventListener("click", copyReport);
    }
    if (els.tokenForm) {
      els.tokenForm.addEventListener("submit", function (event) {
        event.preventDefault();
        var value = els.tokenInput ? els.tokenInput.value.trim() : "";
        if (!value) {
          return;
        }
        state.token = value;
        try {
          sessionStorage.setItem("mi-token", value);
        } catch (error) {
          // ignore
        }
        els.tokenDialog.classList.add("hidden");
        load(state.panel);
      });
    }

    document.addEventListener("visibilitychange", function () {
      if (document.visibilityState === "visible") {
        load(state.panel);
      } else {
        if (state.timer) {
          clearTimeout(state.timer);
          state.timer = null;
        }
      }
    });

    document.addEventListener("keydown", function (event) {
      var target = event.target;
      var tag = target && target.tagName ? target.tagName.toLowerCase() : "";
      if (tag === "input" || tag === "textarea" || tag === "select") {
        return;
      }
      if (event.key === "r" || event.key === "R") {
        load(state.panel);
      } else if (event.key === "t" || event.key === "T") {
        cycleTheme();
      } else if (event.key === "/") {
        event.preventDefault();
        var input = document.querySelector(".filter-row input");
        if (input) {
          input.focus();
        }
      }
    });

    if (window.matchMedia) {
      var query = window.matchMedia("(prefers-color-scheme: light)");
      var listener = function () {
        if (state.theme === "auto") {
          applyTheme("auto");
        }
      };
      if (query.addEventListener) {
        query.addEventListener("change", listener);
      } else if (query.addListener) {
        query.addListener(listener);
      }
    }

    updateRefreshButton();
    if (state.mode !== "window") {
      Array.prototype.forEach.call(document.querySelectorAll(".nav-item"), function (item) {
        item.classList.toggle("active", item.getAttribute("data-panel") === state.panel);
      });
    }
    load(state.panel);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", initialize);
  } else {
    initialize();
  }
})();
