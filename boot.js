import init from "./sun-fit.js";

init().catch(error => {
  document.getElementById("status").textContent = "앱을 시작하지 못했습니다. 새로고침해 주세요.";
  console.error(error);
});
