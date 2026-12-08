(() => {
  const photos = {
    cat: { label: "Cat", url: "https://images.unsplash.com/photo-1514888286974-6c03e2ca1dba?auto=format&fit=crop&w=480&q=75" },
    dog: { label: "Dog", url: "https://images.unsplash.com/photo-1543466835-00a7907e9de1?auto=format&fit=crop&w=480&q=75" },
    bird: { label: "Bird", url: "https://images.unsplash.com/photo-1444464666168-49d633b86797?auto=format&fit=crop&w=480&q=75" },
  };
  const names = ["cat", "dog", "bird"];
  const weights = [[8, -4, -4], [-4, 8, -4], [-4, -4, 8]];
  const correctionBias = [0.02, -0.01, 0.01];
  const fallback = {
    cat: [[.70,.49,.34],[.62,.42,.30],[.39,.30,.25],[.55,.38,.28]],
    dog: [[.65,.48,.34],[.57,.40,.28],[.43,.33,.25],[.58,.41,.29]],
    bird: [[.28,.42,.56],[.34,.50,.65],[.35,.45,.57],[.25,.38,.52]],
  };
  const steps = [
    "1 / 7 · Read RGB pixels from the selected image.",
    "2 / 7 · Convolutions respond to edges and textures.",
    "3 / 7 · Later convolutions build the learned residual F(x).",
    "4 / 7 · Add x and F(x) element by element.",
    "5 / 7 · Global average pooling averages each channel over the 2 × 2 grid.",
    "6 / 7 · The linear layer multiplies the pooled vector by W and adds b.",
    "7 / 7 · Softmax converts the scores to probabilities that sum to 100%.",
  ];

  function init() {
    const root = document.querySelector("#classifier-demo");
    if (!root || root.dataset.ready === "true") return;
    root.dataset.ready = "true";

    const animalButtons = [...root.querySelectorAll("[data-cd-animal]")];
    const imageNodes = [...root.querySelectorAll("[data-cd-image]")];
    const sampleStatus = root.querySelector(".classifier-demo-status");
    const progress = root.querySelector(".classifier-progress");
    const pixelStatus = root.querySelector(".classifier-pixel-status");
    const playButton = root.querySelector("[data-cd-play]");
    const pauseButton = root.querySelector("[data-cd-pause]");
    const nextButton = root.querySelector("[data-cd-next]");
    const delayInput = root.querySelector("[data-cd-delay]");
    const delayOutput = root.querySelector("[data-cd-delay-value]");
    let activeName = "cat";
    let currentStep = -1;
    let timer = 0;
    let requestId = 0;
    let imageTimer = 0;
    let isPlaying = false;

    function focusStep(step) {
      currentStep = step;
      for (let index = 0; index < steps.length; index += 1) {
        root.classList.toggle(`focus-${index}`, index === step);
      }
      if (progress) {
        progress.textContent = step < 0
          ? "Choose Play forward pass; each step waits for the selected delay."
          : steps[step];
      }
    }

    function syncPlaybackControls() {
      if (playButton) {
        playButton.textContent = isPlaying
          ? "Playing…"
          : currentStep === 6 ? "Replay forward pass"
            : currentStep >= 0 ? "Resume forward pass" : "Play forward pass";
      }
      if (pauseButton) pauseButton.disabled = !isPlaying;
    }

    function renderNumbers(cells, source) {
      const rawCells = Array.from({ length: 4 }, (_, index) =>
        Array.from({ length: 3 }, (_, channel) => Number(cells?.[index]?.[channel]))
      );
      const cellsAreNumeric = rawCells.every((cell) => cell.every(Number.isFinite));
      const normalizedCells = cellsAreNumeric
        ? rawCells
        : fallback[activeName].map((cell) => cell.map(Number));
      const displaySource = cellsAreNumeric ? source : "fallback";
      const channelMean = [0, 1, 2].map((channel) =>
        normalizedCells.reduce((total, cell) => total + cell[channel], 0) / normalizedCells.length
      );
      const residual = normalizedCells.map((cell) => cell.map((value, channel) =>
        0.18 * (value - channelMean[channel]) + correctionBias[channel]
      ));
      const sum = normalizedCells.map((cell, index) => cell.map((value, channel) =>
        Math.max(0, Math.min(1, value + residual[index][channel]))
      ));
      const pooled = [0, 1, 2].map((channel) =>
        sum.reduce((total, cell) => total + cell[channel], 0) / sum.length
      );
      const logits = weights.map((row) =>
        row.reduce((total, weight, channel) => total + weight * pooled[channel], 0)
      );
      const maxScore = Math.max(...logits);
      const exp = logits.map((score) => Math.exp(score - maxScore));
      const expSum = exp.reduce((total, value) => total + value, 0);
      const probabilities = exp.map((value) => value / expSum);
      const number = (value) => {
        const numeric = Number(value);
        return Number.isFinite(numeric) ? numeric.toFixed(2) : "0.00";
      };
      const signed = (value) => `${value >= 0 ? "+" : ""}${number(value)}`;
      const rgb = (values) => `R ${number(values[0])} · G ${number(values[1])} · B ${number(values[2])}`;

      normalizedCells.forEach((cell, index) => {
        const x = root.querySelector(`[data-cd-x="${index}"]`);
        const fx = root.querySelector(`[data-cd-fx="${index}"]`);
        const y = root.querySelector(`[data-cd-y="${index}"]`);
        if (x) x.textContent = rgb(cell);
        if (fx) fx.textContent = rgb(residual[index].map(signed));
        if (y) y.textContent = rgb(sum[index]);
      });

      ["r", "g", "b"].forEach((channel, index) => {
        const formula = root.querySelector(`[data-cd-gap-formula="${channel}"]`);
        const pooledValue = root.querySelector(`[data-cd-pool="${channel}"]`);
        if (formula) formula.textContent = `(${sum.map((cell) => number(cell[index])).join(" + ")}) / 4 = ${number(pooled[index])}`;
        if (pooledValue) pooledValue.textContent = number(pooled[index]);
      });

      names.forEach((name, index) => {
        const score = root.querySelector(`[data-cd-logit="${name}"]`);
        const numericScore = root.querySelector(`[data-cd-number-logit="${name}"]`);
        const bar = root.querySelector(`[data-cd-prob="${name}"]`);
        const percent = root.querySelector(`[data-cd-percent="${name}"]`);
        const mathPercent = root.querySelector(`[data-cd-math-prob="${name}"]`);
        const value = `${(probabilities[index] * 100).toFixed(1)}%`;
        if (score) score.textContent = number(logits[index]);
        if (numericScore) numericScore.textContent = number(logits[index]);
        if (bar) bar.style.width = value;
        if (percent) percent.textContent = value;
        if (mathPercent) mathPercent.textContent = value;
      });

      if (pixelStatus) {
        pixelStatus.textContent = displaySource === "image"
          ? "RGB values sampled from this photo · residual and classifier weights are illustrative."
          : "Image pixel access was blocked; showing fallback RGB values for this sample.";
      }
    }

    function useFallback(name, id) {
      if (id === requestId) renderNumbers(fallback[name], "fallback");
    }

    function samplePhoto(photo, name, id) {
      const canvas = document.createElement("canvas");
      const size = 32;
      canvas.width = size;
      canvas.height = size;
      const context = canvas.getContext("2d", { willReadFrequently: true });
      if (!context) return useFallback(name, id);
      const image = new Image();
      image.crossOrigin = "anonymous";
      image.onload = () => {
        if (id !== requestId) return;
        window.clearTimeout(imageTimer);
        try {
          context.drawImage(image, 0, 0, size, size);
          const data = context.getImageData(0, 0, size, size).data;
          const sums = Array.from({ length: 4 }, () => [0, 0, 0]);
          const counts = [0, 0, 0, 0];
          for (let y = 0; y < size; y += 1) {
            for (let x = 0; x < size; x += 1) {
              const cell = (y >= size / 2 ? 2 : 0) + (x >= size / 2 ? 1 : 0);
              const offset = (y * size + x) * 4;
              for (let channel = 0; channel < 3; channel += 1) sums[cell][channel] += data[offset + channel] / 255;
              counts[cell] += 1;
            }
          }
          renderNumbers(sums.map((cell, index) => cell.map((value) => value / counts[index])), "image");
        } catch {
          useFallback(name, id);
        }
      };
      image.onerror = () => {
        if (id !== requestId) return;
        window.clearTimeout(imageTimer);
        useFallback(name, id);
      };
      imageTimer = window.setTimeout(() => useFallback(name, id), 8000);
      image.src = photo.url;
    }

    function selectAnimal(name) {
      const photo = photos[name];
      if (!photo) return;
      activeName = name;
      isPlaying = false;
      window.clearTimeout(timer);
      root.classList.remove("is-playing");
      focusStep(-1);
      syncPlaybackControls();
      animalButtons.forEach((button) => {
        const selected = button.dataset.cdAnimal === name;
        button.classList.toggle("selected", selected);
        button.classList.toggle("bg-primary", selected);
        button.classList.toggle("text-primary-foreground", selected);
        button.classList.toggle("bg-background", !selected);
        button.classList.toggle("text-foreground", !selected);
        button.classList.toggle("border-border", !selected);
        button.setAttribute("aria-pressed", String(selected));
      });
      imageNodes.forEach((image) => {
        image.src = photo.url;
        image.alt = image.classList.contains("sum-overlay")
          ? `Illustrative residual overlay on the ${photo.label.toLowerCase()} image`
          : `${photo.label} photo in an illustrative ResNet stage`;
      });
      if (sampleStatus) sampleStatus.textContent = `${photo.label} selected · image-derived RGB values and the toy classifier update below.`;
      window.clearTimeout(imageTimer);
      const id = ++requestId;
      samplePhoto(photo, name, id);
    }

    function scheduleStep() {
      if (!isPlaying) return;
      timer = window.setTimeout(() => {
        if (!isPlaying) return;
        if (currentStep >= 6) {
          isPlaying = false;
          root.classList.remove("is-playing");
          syncPlaybackControls();
          if (progress) progress.textContent = "Forward pass complete · replay or choose another photo.";
          return;
        }
        focusStep(currentStep + 1);
        scheduleStep();
      }, Number(delayInput?.value || 1200));
    }

    playButton?.addEventListener("click", () => {
      if (isPlaying) return;
      if (currentStep < 0 || currentStep >= 6) focusStep(0);
      isPlaying = true;
      root.classList.add("is-playing");
      syncPlaybackControls();
      scheduleStep();
    });
    pauseButton?.addEventListener("click", () => {
      isPlaying = false;
      window.clearTimeout(timer);
      root.classList.remove("is-playing");
      syncPlaybackControls();
      if (progress) progress.textContent = currentStep < 0 ? "Paused · ready to play." : `Paused · ${steps[currentStep]}`;
    });
    nextButton?.addEventListener("click", () => {
      isPlaying = false;
      window.clearTimeout(timer);
      root.classList.remove("is-playing");
      focusStep(currentStep < 0 || currentStep >= 6 ? 0 : currentStep + 1);
      syncPlaybackControls();
    });
    delayInput?.addEventListener("input", () => {
      if (delayOutput) delayOutput.textContent = `${(Number(delayInput.value) / 1000).toFixed(1)} s`;
    });
    animalButtons.forEach((button) => button.addEventListener("click", () => selectAnimal(button.dataset.cdAnimal)));

    selectAnimal(activeName);
  }

  window.initResnetClassifierDemo = init;
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init, { once: true });
  else init();
})();