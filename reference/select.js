// The parts of shadcn's Select, and Base UI 1.6.0's placing of the list over the trigger
// (alignItemWithTrigger, in select/popup/SelectPopup.js).
const trigger = (text, cls = "", attrs = "", width = 144) =>
  `<button class="trigger ${cls}" ${attrs} style="width: ${width}px"><span>${text}</span>${icons.chevronDown}</button>`
const item = (text, chosen) => {
  const cls = text === chosen ? "focus" : text.startsWith("!") ? "disabled" : ""
  return `<div class="item ${cls}"><span>${text.replace("!", "")}</span>${text === chosen ? icons.check : ""}</div>`
}
const group = (label, items, chosen) =>
  `<div class="group"><div class="group-label">${label}</div>${items.map((text) => item(text, chosen)).join("")}</div>`

const openOver = (button, body) => {
  const content = Object.assign(document.createElement("div"), { className: "content", innerHTML: `<div class="list">${body}</div>` })
  document.body.append(content)
  const list = content.firstChild, at = button.getBoundingClientRect()
  content.style.width = `${at.width}px`
  const box = (el) => el.getBoundingClientRect()
  const middle = (el) => box(el).top + box(el).height / 2
  const value = button.querySelector("span"), text = content.querySelector(".item.focus span")
  const left = box(content).left + box(value).left - box(text).left
  const uncut = middle(value) - (middle(text) - box(content).top)
  const top = Math.max(uncut, 10), height = Math.min(uncut + box(content).height, innerHeight - 10) - top
  Object.assign(content.style, { left: `${left}px`, top: `${top}px`, height: `${height}px` })
  list.scrollTop = top - uncut
  if (list.scrollTop >= 1) content.insertAdjacentHTML("beforeend", `<div class="scroll up">${icons.chevronUp}</div>`)
  if (list.scrollHeight - list.clientHeight - list.scrollTop >= 1)
    content.insertAdjacentHTML("beforeend", `<div class="scroll down">${icons.chevronDown}</div>`)
}
