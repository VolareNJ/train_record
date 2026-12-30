(() => {
    const chart = document.getElementById("trendChart");
    const figure = chart.closest(".trend");
    const date = figure.querySelector(".readout time");
    const legend = figure.querySelectorAll(".legend button");
    const samples = chart.querySelectorAll("g[data-date]");
    const last = samples.length - 1;
    let current = last;

    function select(index) {
        samples[current].classList.remove("selected");
        current = Math.min(last, Math.max(0, index));
        const sample = samples[current];
        sample.classList.add("selected");
        date.textContent = sample.dataset.date;
        sample.querySelectorAll("circle").forEach((dot, i) => {
            legend[i].querySelector("b").textContent = dot.dataset.value;
        });
    }

    function point(event) {
        const box = chart.getBoundingClientRect();
        select(Math.round((event.clientX - box.left) / box.width * last));
    }

    chart.addEventListener("pointermove", point);
    chart.addEventListener("pointerdown", point);
    chart.addEventListener("keydown", event => {
        if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
            event.preventDefault();
            select(current + (event.key === "ArrowLeft" ? -1 : 1));
        }
    });
    legend.forEach((button, i) => button.addEventListener("click", () => {
        const hide = button.getAttribute("aria-pressed") === "true";
        if (hide && figure.querySelectorAll('.legend button[aria-pressed="true"]').length === 1) return;
        button.setAttribute("aria-pressed", String(!hide));
        chart.querySelectorAll(`.series${i}`).forEach(item => {
            item.style.display = hide ? "none" : "";
        });
    }));
    select(last);
})();
