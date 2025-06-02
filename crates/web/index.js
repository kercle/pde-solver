import './index.css';
import 'mathjax/es5/output/chtml/fonts/woff-v2/MathJax_Zero.woff';
import 'mathjax/es5/output/chtml/fonts/woff-v2/MathJax_Main-Regular.woff';
import 'mathjax/es5/output/chtml/fonts/woff-v2/MathJax_Math-Italic.woff';


window.MathJax = {
  tex: {
    inlineMath: [['$', '$'], ['\\(', '\\)']]
  },
  chtml: {
    fontURL: '/fonts'
  }
};

import('./pkg').then(wasm => {
  // Setup:
  // ======

  import('mathjax/es5/tex-mml-chtml.js').then(() => {
    window.MathJax.startup.promise.then(() => {
      window.MathJax.typesetPromise();
    });
  });

  let canvas = document.getElementById('canvas');
  // canvas.width = window.innerWidth;
  canvas.width = canvas.clientWidth;
  canvas.height = canvas.clientHeight;

  let renderer = wasm.init();
  let scene = wasm.init_scene(canvas.clientWidth, canvas.clientHeight);

  wasm.draw_scene(renderer, scene);

  window.addEventListener('resize', () => {
    canvas.width = canvas.clientWidth;
    canvas.height = canvas.clientHeight;

    wasm.resize_viewport(renderer, scene, canvas.clientWidth, canvas.clientHeight);
  });

  // Camera controls:
  // ================

  let isDragging = false;
  let lastX = 0;
  let lastY = 0;

  canvas.addEventListener('wheel', (event) => {
    event.preventDefault();

    if (Math.abs(event.deltaY) < 0.01) return;

    const delta = event.deltaY / Math.abs(event.deltaY);

    wasm.zoom_canvas(renderer, scene, delta * 0.2);
  });

  canvas.addEventListener('mousedown', (event) => {
    isDragging = true;
    lastX = event.clientX;
    lastY = event.clientY;
  });

  canvas.addEventListener('mousemove', (event) => {
    if (!isDragging) return;

    const deltaX = event.clientX - lastX;
    const deltaY = event.clientY - lastY;

    wasm.rotate_camera(renderer, scene, 0.01 * deltaX, 0.01 * deltaY);

    lastX = event.clientX;
    lastY = event.clientY;
  });

  canvas.addEventListener('mouseup', () => {
    isDragging = false;
  });

  // Optional: handle mouse leaving the canvas
  canvas.addEventListener('mouseleave', () => {
    isDragging = false;
  });

  // Sidebar controls:
  // =================

  document.getElementById('reset-view').addEventListener('click', () => {
    wasm.reset_view(renderer, scene);
  });

  document.getElementById('mesh-select').addEventListener('change', (event) => {
    wasm.render_with_mesh(renderer, scene, event.target.value);
  });

  document.getElementById('source-function-select').addEventListener('change', (event) => {
    wasm.render_with_source_function(renderer, scene, event.target.value);
  }, false);
}).catch(console.error);
