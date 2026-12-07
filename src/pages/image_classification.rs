use dioxus::prelude::*;

#[component]
pub fn ImageClassificationPage() -> Element {
    use_effect(move || {
        document::eval("window.initResnetLab && window.initResnetLab();");
    });
    let mut motion = use_signal(|| true);
    let mut metric_focus = use_signal(|| "Bird".to_string());

    rsx! {
        document::Stylesheet { href: asset!("/assets/styles/image_classification.css") }
        script { src: asset!("/assets/js/resnet_lab.js"), defer: true }

        main { class: if motion() { "resnet-page bg-background text-foreground resnet-motion" } else { "resnet-page bg-background text-foreground" },
            header { class: "resnet-hero",
                div { class: "resnet-orbit orbit-one", }
                div { class: "resnet-orbit orbit-two", }
                span { class: "resnet-eyebrow", "IMAGE CLASSIFICATION / RESNET" }
                h1 { "A network that learns what to add." }
                p { "Follow an image from pixels to prediction. See residual blocks refine features, why skip connections help, and how class scores become useful metrics." }
                button {
                    class: "resnet-motion-toggle",
                    r#type: "button",
                    aria_pressed: "{motion}",
                    onclick: move |_| motion.set(!motion()),
                    if motion() { "Pause motion" } else { "Play motion" }
                }
                div { class: "hero-flow",
                    div { class: "hero-node image-node", span { "INPUT" } strong { "RGB image" } small { "224 × 224 × 3" } }
                    div { class: "hero-wire", }
                    div { class: "hero-node", span { "FEATURES" } strong { "Residual stages" } small { "learned refinements" } }
                    div { class: "hero-wire", }
                    div { class: "hero-node score-node", span { "OUTPUT" } strong { "Cat · 92%" } small { "highest score wins" } }
                }
            }

            section { class: "resnet-section bg-background border-border residual-section",
                div { class: "resnet-section-title",
                    span { "01 / THE CORE IDEA" }
                    h2 { "Learn the correction, keep the useful signal." }
                    p { "A residual block carries input x straight to the sum. Its learned branch F(x) predicts an update. If no change is needed, the branch can output zero and the block passes x through." }
                }
                div { class: "residual-demo",
                    div { class: "tensor-card input-tensor",
                        span { "INPUT x" } strong { "[100, 100, 100]" }
                        div { class: "tensor-bars", i {}, i {}, i {} }
                    }
                    div { class: "branch-stack",
                        div { class: "branch-line skip-line", } div { class: "skip-label", "skip carries x" }
                        div { class: "branch-line learned-line", } div { class: "learned-label", "learned branch F(x)" }
                    }
                    div { class: "sum-node", "+" }
                    div { class: "tensor-card update-tensor",
                        span { "UPDATE F(x)" } strong { "[−2, +3, 0]" }
                        div { class: "tensor-bars update-bars", i {}, i {}, i {} }
                    }
                    div { class: "sum-wire", }
                    div { class: "tensor-card output-tensor",
                        span { "OUTPUT y = x + F(x)" } strong { "[98, 103, 100]" }
                        div { class: "tensor-bars output-bars", i {}, i {}, i {} }
                    }
                }
                div { class: "resnet-photo-lab", id: "resnet-lab",
                    div { class: "resnet-lab-heading",
                        div { span { "REAL IMAGE · PIXEL-LEVEL RESIDUAL" } h3 { "See correction being added to an image." } }
                        p { "Choose sample or upload image. We build a coarse baseline, compute signed per-pixel correction, then add adjustable fraction back. This is exact image arithmetic teaching residual addition; it is not a trained ResNet prediction." }
                    }
                    div { class: "resnet-lab-tools",
                        div { class: "resnet-samples", role: "group", aria_label: "Choose sample image",
                            button { class: "resnet-sample selected", r#type: "button", "data-resnet-sample": "cat", "data-image-url": "https://images.unsplash.com/photo-1514888286974-6c03e2ca1dba?auto=format&fit=crop&w=640&q=75", "data-image-alt": "Tabby cat portrait", img { src: "https://images.unsplash.com/photo-1514888286974-6c03e2ca1dba?auto=format&fit=crop&w=180&q=65", alt: "Tabby cat sample" } span { "Cat" } }
                            button { class: "resnet-sample", r#type: "button", "data-resnet-sample": "dog", "data-image-url": "https://images.unsplash.com/photo-1543466835-00a7907e9de1?auto=format&fit=crop&w=640&q=75", "data-image-alt": "Dog portrait", img { src: "https://images.unsplash.com/photo-1543466835-00a7907e9de1?auto=format&fit=crop&w=180&q=65", alt: "Dog sample" } span { "Dog" } }
                            button { class: "resnet-sample", r#type: "button", "data-resnet-sample": "bird", "data-image-url": "https://images.unsplash.com/photo-1444464666168-49d633b86797?auto=format&fit=crop&w=640&q=75", "data-image-alt": "Kingfisher perched on a branch", img { src: "https://images.unsplash.com/photo-1444464666168-49d633b86797?auto=format&fit=crop&w=180&q=65", alt: "Bird sample" } span { "Bird" } }
                        }
                        label { class: "resnet-upload",
                            span { "Upload your own" }
                            input { id: "resnet-upload", r#type: "file", accept: "image/*" }
                        }
                        a { class: "resnet-photo-credit", href: "https://unsplash.com/license", target: "_blank", rel: "noreferrer", "Sample photos · Unsplash License" }
                    }
                    div { class: "resnet-adjustments",
                        label { r#for: "resnet-block-size", span { strong { "Baseline detail" } small { "Larger blocks discard more image detail." } } output { id: "resnet-block-value", "8 px" } }
                        input { id: "resnet-block-size", r#type: "range", min: "2", max: "24", value: "8", step: "2" }
                        label { r#for: "resnet-strength", span { strong { "Correction strength" } small { "0 = baseline · 100% = exact reconstruction" } } output { id: "resnet-strength-value", "100%" } }
                        input { id: "resnet-strength", r#type: "range", min: "0", max: "150", value: "100", step: "5" }
                    }
                    div { class: "resnet-canvas-grid",
                        figure { class: "resnet-image-panel", figcaption { strong { "1 · Target image" } small { "Original pixel values" } } canvas { id: "resnet-original", width: "192", height: "128" } }
                        figure { class: "resnet-image-panel", figcaption { strong { "2 · Baseline x" } small { "Downsample, then enlarge" } } canvas { id: "resnet-baseline", width: "192", height: "128" } }
                        figure { class: "resnet-image-panel", figcaption { strong { "3 · Correction F(x)" } small { "Target − baseline · signed" } } canvas { id: "resnet-residual", width: "192", height: "128" } }
                        figure { class: "resnet-image-panel", figcaption { strong { "4 · Add them" } small { "Baseline + strength × correction" } } canvas { id: "resnet-rebuilt", width: "192", height: "128" } }
                    }
                    div { class: "resnet-pixel-readout", id: "resnet-pixel-readout", "Choose a pixel on any panel to inspect its RGB values and residual arithmetic." }
                    div { class: "resnet-lab-status", id: "resnet-lab-status", role: "status", "Loading sample image…" }
                }
                div { class: "resnet-callout",
                    strong { "Think: preserve, then refine." }
                    span { "Skip path protects existing features; learned path adjusts them. Addition happens element by element, before the block’s final ReLU." }
                }
            }

            section { class: "resnet-section bg-background border-border block-section",
                div { class: "resnet-section-title",
                    span { "02 / INSIDE A BASIC BLOCK" }
                    h2 { "Two paths meet at addition." }
                    p { "Convolutions learn local patterns. Batch normalization stabilizes activations. ReLU adds nonlinearity. The skip path is identity when shapes match; stage changes use a projection to match dimensions." }
                }
                div { class: "block-visual",
                    div { class: "block-input", "x" }
                    div { class: "block-path learned-path",
                        div { class: "block-step", "3×3 Conv" }
                        div { class: "block-step", "BatchNorm" }
                        div { class: "block-step relu-step", "ReLU" }
                        div { class: "block-step", "3×3 Conv" }
                        div { class: "block-step", "BatchNorm" }
                    }
                    div { class: "block-path shortcut-path",
                        div { class: "block-step shortcut-step", "Identity skip" }
                    }
                    div { class: "block-add", "+" }
                    div { class: "block-final", "ReLU" }
                    div { class: "block-output", "y" }
                }
                div { class: "shape-note",
                    span { class: "shape-pill", "56 × 56 × 64" }
                    span { "same shape: direct identity skip" }
                    span { class: "shape-pill shape-next", "28 × 28 × 128" }
                    span { "stage transition: stride-2 projection matches shape" }
                }
            }

            section { class: "resnet-section bg-background border-border gradient-section",
                div { class: "resnet-section-title",
                    span { "03 / WHY DEEP NETWORKS CAN LEARN" }
                    h2 { "At the sum, gradient has a direct route back." }
                    p { "During training, gradients travel backward through the learned branch and the skip branch. Identity skips let part of the gradient bypass convolutions in that block, helping deep stacks stay trainable." }
                }
                div { class: "gradient-visual",
                    div { class: "gradient-node", "Loss" }
                    div { class: "gradient-split", }
                    div { class: "gradient-track grad-learned",
                        span { "learned branch" }
                        div { class: "grad-box", "Conv" } div { class: "grad-box", "Conv" }
                    }
                    div { class: "gradient-track grad-skip",
                        span { "direct skip" }
                        div { class: "grad-box direct-box", "identity" }
                    }
                    div { class: "gradient-merge", }
                    div { class: "gradient-node grad-input", "earlier features" }
                }
                div { class: "resnet-callout",
                    strong { "At addition: gradient splits." }
                    span { "This is a direct path through the sum, not a guarantee that every gradient is unchanged across the whole network." }
                }
            }

            section { class: "resnet-section bg-background border-border classifier-section",
                div { class: "resnet-section-title",
                    span { "04 / IMAGE TO LABEL" }
                    h2 { "Features become class scores." }
                    p { "ResNet-18 repeatedly reduces spatial size while increasing feature channels. Global average pooling summarizes each channel; a linear layer scores each class." }
                }
                div { class: "classifier-flow",
                    div { class: "stage-card stage-image",
                        span { "PHOTO" }
                        div { class: "photo-art", div { class: "sun", } div { class: "mountain", } div { class: "cat-shape", } }
                        strong { "RGB input" } small { "224 × 224 × 3" }
                    }
                    div { class: "stage-arrow", "›" }
                    div { class: "stage-card feature-stage",
                        span { "STEM + RESIDUAL STAGES" }
                        div { class: "feature-stack",
                            div { class: "feature-map map-a", }
                            div { class: "feature-map map-b", }
                            div { class: "feature-map map-c", }
                        }
                        strong { "7 × 7 × 512" } small { "learned feature maps" }
                    }
                    div { class: "stage-arrow", "›" }
                    div { class: "stage-card pool-stage",
                        span { "GLOBAL AVERAGE POOL" }
                        div { class: "pool-grid", for idx in 0..16 { i { key: "{idx}" } } }
                        strong { "512 values" } small { "one average per channel" }
                    }
                    div { class: "stage-arrow", "›" }
                    div { class: "stage-card scores-stage",
                        span { "CLASS SCORES" }
                        div { class: "score-row winner", span { "cat" } i { b {} } strong { "2.4" } }
                        div { class: "score-row", span { "dog" } i { b {} } strong { "0.7" } }
                        div { class: "score-row", span { "bird" } i { b {} } strong { "−1.2" } }
                        small { "logits · highest wins" }
                    }
                }
                div { class: "stage-shapes",
                    span { "56×56×64" } span { "→" } span { "28×28×128" } span { "→" } span { "14×14×256" } span { "→" } span { "7×7×512" }
                }
                div { class: "resnet-callout",
                    strong { "Logit is raw class score." }
                    span { "Softmax can convert logits to probabilities. For single-label classification, highest logit and highest softmax probability give same winning class." }
                }
                div { class: "class-example-strip",
                    figure { class: "class-example-card",
                        svg { view_box: "0 0 200 120", role: "img",
                            title { "Illustration of a cat in a garden" }
                            rect { x: "0", y: "0", width: "200", height: "120", rx: "12", fill: "var(--muted)" }
                            circle { cx: "156", cy: "27", r: "13", fill: "var(--chart-3)" }
                            path { d: "M0 93 Q50 57 100 92 T200 82 V120 H0Z", fill: "var(--chart-2)" }
                            path { d: "M76 85 L81 45 L101 62 L119 44 L126 88 Q102 104 76 85Z", fill: "var(--primary)" }
                            circle { cx: "94", cy: "72", r: "2.5", fill: "var(--primary-foreground)" }
                            circle { cx: "110", cy: "72", r: "2.5", fill: "var(--primary-foreground)" }
                            path { d: "M98 81 Q102 85 106 81 M88 80 L70 77 M89 84 L71 87 M116 80 L134 77 M115 84 L133 87", stroke: "var(--primary-foreground)", stroke_width: "2", fill: "none" }
                        }
                        figcaption { strong { "Cat" } span { "pointed ears · whiskers" } }
                    }
                    figure { class: "class-example-card",
                        svg { view_box: "0 0 200 120", role: "img",
                            title { "Illustration of a dog in a garden" }
                            rect { x: "0", y: "0", width: "200", height: "120", rx: "12", fill: "var(--muted)" }
                            circle { cx: "155", cy: "25", r: "12", fill: "var(--chart-3)" }
                            path { d: "M0 96 Q46 74 94 93 T200 85 V120 H0Z", fill: "var(--chart-1)" }
                            path { d: "M75 56 Q61 40 68 29 Q83 30 88 49 Q104 42 119 51 Q134 38 144 49 L136 83 Q110 103 82 84Z", fill: "var(--chart-3)" }
                            ellipse { cx: "106", cy: "72", rx: "19", ry: "14", fill: "var(--secondary)" }
                            circle { cx: "93", cy: "58", r: "2.5", fill: "var(--foreground)" }
                            circle { cx: "119", cy: "58", r: "2.5", fill: "var(--foreground)" }
                            ellipse { cx: "106", cy: "68", rx: "4", ry: "3", fill: "var(--foreground)" }
                        }
                        figcaption { strong { "Dog" } span { "muzzle · floppy ears" } }
                    }
                    figure { class: "class-example-card",
                        svg { view_box: "0 0 200 120", role: "img",
                            title { "Illustration of a bird on a branch" }
                            rect { x: "0", y: "0", width: "200", height: "120", rx: "12", fill: "var(--muted)" }
                            circle { cx: "158", cy: "25", r: "13", fill: "var(--chart-3)" }
                            path { d: "M28 100 Q91 86 177 95", stroke: "var(--chart-2)", stroke_width: "8", fill: "none" }
                            ellipse { cx: "99", cy: "63", rx: "31", ry: "23", fill: "var(--chart-1)" }
                            path { d: "M96 62 Q116 48 124 68 Q113 79 96 62Z", fill: "var(--primary)" }
                            circle { cx: "116", cy: "56", r: "13", fill: "var(--chart-1)" }
                            circle { cx: "120", cy: "53", r: "2.5", fill: "var(--foreground)" }
                            path { d: "M129 55 L146 61 L129 65Z M87 83 L85 96 M102 84 L105 96", fill: "var(--chart-3)" }
                        }
                        figcaption { strong { "Bird" } span { "beak · wing · eye" } }
                    }
                }
            }

            section { class: "resnet-section bg-background border-border super-section",
                div { class: "resnet-section-title",
                    span { "05 / SAME IDEA, PIXELS" }
                    h2 { "Super-resolution: predict missing detail as a residual." }
                    p { "Upsampling creates a coarse baseline at target size. A network predicts the difference between that baseline and the sharp target. Add the correction to recover sharper edges." }
                }
                div { class: "super-flow",
                    div { class: "super-image low-res",
                        div { class: "pixel-art", }
                        strong { "Low resolution" } small { "coarse source" }
                    }
                    div { class: "super-arrow", "+" }
                    div { class: "super-image baseline-image",
                        div { class: "soft-art", }
                        strong { "Upsampled baseline" } small { "structure preserved" }
                    }
                    div { class: "super-arrow", "+" }
                    div { class: "super-image residual-image",
                        div { class: "edge-art", }
                        strong { "Predicted residual" } small { "signed pixel corrections" }
                    }
                    div { class: "super-arrow equals", "=" }
                    div { class: "super-image sharp-image",
                        div { class: "sharp-art", }
                        strong { "Sharper output" } small { "baseline + correction" }
                    }
                }
            }

            section { class: "resnet-section bg-background border-border ode-section",
                div { class: "resnet-section-title",
                    span { "06 / A USEFUL CONNECTION" }
                    h2 { "Residual updates resemble one Euler step." }
                    p { "A ResNet block adds a finite learned increment. Forward Euler adds a rate multiplied by a time step. Neural ODEs learn a rate field and use a solver to integrate it." }
                }
                div { class: "ode-visual",
                    div { class: "ode-equation", "xₖ₊₁ = xₖ + F(xₖ)" }
                    div { class: "ode-particle-track",
                        div { class: "ode-dot dot-start", "xₖ" }
                        div { class: "ode-vector", "F(xₖ)" }
                        div { class: "ode-dot dot-end", "xₖ₊₁" }
                    }
                    div { class: "ode-equation ode-equation-small", "xₖ₊₁ = xₖ + Δt · f(xₖ)" }
                    p { "ResNet residual corresponds to the whole increment Δt · f(xₖ), not just the instantaneous rate f(xₖ)." }
                }
            }

            section { class: "resnet-section bg-background border-border metrics-section",
                div { class: "resnet-section-title",
                    span { "07 / MEASURE THE CLASSIFIER" }
                    h2 { "Accuracy hides which classes get missed." }
                    p { "These 15 fixed examples have 11 correct predictions: 73.3% accuracy. Select a class to inspect its row, precision, recall, and F1." }
                }
                div { class: "metrics-layout",
                    div { class: "confusion-card",
                        div { class: "matrix-labels", span { "ACTUAL ↓ / PREDICTED →" } span { "CAT" } span { "DOG" } span { "BIRD" } }
                        div { class: "matrix-row",
                            strong { "CAT" }
                            button { class: if metric_focus() == "Cat" { "matrix-cell correct-cell selected-metric" } else { "matrix-cell correct-cell" }, r#type: "button", onclick: move |_| metric_focus.set("Cat".to_string()), "6" }
                            button { class: "matrix-cell", r#type: "button", onclick: move |_| metric_focus.set("Cat".to_string()), "1" }
                            button { class: "matrix-cell", r#type: "button", onclick: move |_| metric_focus.set("Cat".to_string()), "0" }
                        }
                        div { class: "matrix-row",
                            strong { "DOG" }
                            button { class: "matrix-cell", r#type: "button", onclick: move |_| metric_focus.set("Dog".to_string()), "1" }
                            button { class: if metric_focus() == "Dog" { "matrix-cell correct-cell selected-metric" } else { "matrix-cell correct-cell" }, r#type: "button", onclick: move |_| metric_focus.set("Dog".to_string()), "3" }
                            button { class: "matrix-cell", r#type: "button", onclick: move |_| metric_focus.set("Dog".to_string()), "0" }
                        }
                        div { class: "matrix-row",
                            strong { "BIRD" }
                            button { class: "matrix-cell", r#type: "button", onclick: move |_| metric_focus.set("Bird".to_string()), "1" }
                            button { class: "matrix-cell", r#type: "button", onclick: move |_| metric_focus.set("Bird".to_string()), "1" }
                            button { class: if metric_focus() == "Bird" { "matrix-cell correct-cell selected-metric" } else { "matrix-cell correct-cell" }, r#type: "button", onclick: move |_| metric_focus.set("Bird".to_string()), "2" }
                        }
                        small { "Diagonal cells are correct classifications." }
                    }
                    div { class: "metric-explain",
                        span { class: "metric-selected", "SELECTED CLASS · {metric_focus}" }
                        h3 { "Precision asks: were class guesses right?" }
                        div { class: "metric-formula", "TP / (TP + FP)" }
                        h3 { "Recall asks: did we find actual examples?" }
                        div { class: "metric-formula", "TP / (TP + FN)" }
                        div { class: "metric-cards",
                            div { strong { "73.3%" } span { "accuracy · 11 / 15" } }
                            div { strong { if metric_focus() == "Bird" { "100%" } else if metric_focus() == "Cat" { "75%" } else { "75%" } } span { "precision · {metric_focus}" } }
                            div { strong { if metric_focus() == "Bird" { "50%" } else if metric_focus() == "Cat" { "85.7%" } else { "75%" } } span { "recall · {metric_focus}" } }
                            div { strong { if metric_focus() == "Bird" { "66.7%" } else if metric_focus() == "Cat" { "80%" } else { "75%" } } span { "F1 · {metric_focus}" } }
                        }
                    }
                }
                div { class: "metric-ribbon",
                    div { strong { "Imbalanced data" } span { "90 cats, 9 dogs, 1 bird; predict cat every time = 90% accuracy, but 0% bird recall." } }
                    div { strong { "Macro average" } span { "Each class score gets equal weight." } }
                    div { strong { "Micro average" } span { "Pool counts first; single-label multiclass precision, recall, and F1 equal accuracy." } }
                }
                div { class: "other-metrics",
                    span { "MORE WAYS TO MEASURE" }
                    div { strong { "Specificity" } small { "How well negatives are rejected." } }
                    div { strong { "ROC-AUC" } small { "How well scores rank positives above negatives." } }
                    div { strong { "Average precision" } small { "Precision across ranked recall." } }
                    div { strong { "Log loss" } small { "Penalizes confident wrong probabilities." } }
                    div { strong { "Top-k accuracy" } small { "True class appears in top k guesses." } }
                }
            }

            footer { class: "resnet-footer",
                span { "TAKEAWAY" }
                strong { "ResNet learns useful refinements while preserving a direct path for information and gradients." }
            }
        }
    }
}
