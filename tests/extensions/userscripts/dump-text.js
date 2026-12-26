// Loaded by run.py: prints what the page shows once its timers have run.
window.addEventListener("load", () => setTimeout(() => console.log("PAGE TEXT\n" + document.body.innerText + "\nPAGE END"), 1500));
