import './index.css';
import '@fortawesome/fontawesome-free/css/solid.css';
import '@fortawesome/fontawesome-free/css/fontawesome.css';

import './fonts.js';

window.MathJax = {
  tex: {
    inlineMath: [['$', '$'], ['\\(', '\\)']]
  },
  chtml: {
    fontURL: 'fonts'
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

  // 3D View menu:
  // =================

  document.getElementById('reset-view').addEventListener('click', () => {
    wasm.reset_view(renderer, scene);
  });

  document.getElementById('toggle-projection').addEventListener('click', () => {
    wasm.toggle_projection(renderer, scene);
  });


  // Sidebar controls:
  // =================

  const Function = {
    SourceFunction: "f",
    BoundaryFunction: "g",
  };

  document.getElementById('mesh-select').addEventListener('change', (event) => {
    wasm.render_with_mesh(renderer, scene, event.target.value);
  });

  const editFunction = (display_elem_id, input_elem_id) => {
    const disp = document.getElementById(display_elem_id);
    const input = document.getElementById(input_elem_id);

    disp.style.display = 'none';
    input.style.display = '';

    input.focus();
    input.select();
  }

  const submitFunction = (func, display_elem_id, input_elem_id) => {
    const disp = document.getElementById(display_elem_id);
    const input = document.getElementById(input_elem_id);

    const latex_elem = disp.querySelector('div[name="latex-code"]');

    try {
      let rendered_formula = "\\text{Invalid function}";
      if (func == Function.SourceFunction) {
        rendered_formula = wasm.render_with_source_function(renderer, scene, input.value);
      } else {
        rendered_formula = wasm.render_with_boundary_function(renderer, scene, input.value);
      }

      disp.classList.remove('border', 'border-red-500', 'bg-red-100', 'text-red-700', 'p-2');
      latex_elem.innerHTML = `$$${func}(x,y) = ${rendered_formula}$$`;
    } catch (e) {
      disp.classList.add('border', 'border-red-500', 'bg-red-100', 'text-red-700', 'p-2');
      latex_elem.innerHTML = `${e}`;
      console.error(e);
    }

    input.style.display = 'none';
    disp.style.display = '';
    if (window.MathJax) MathJax.typesetPromise();
  };

  const updateAlphaBeta = () => {
    const alpha = document.getElementById('alpha-input').value;
    const beta_x = document.getElementById('beta-x-input').value;
    const beta_y = document.getElementById('beta-y-input').value;

    wasm.update_alpha_beta(renderer, scene, alpha, beta_x, beta_y);
  }

  document.getElementById('source-function-input').addEventListener('blur', (_) => {
    submitFunction(Function.SourceFunction, 'source-function-display', 'source-function-input');
  });

  document.getElementById('source-function-input').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      submitFunction(Function.SourceFunction, 'source-function-display', 'source-function-input');
    }
  });

  document.getElementById('source-function-display').addEventListener('click', () => {
    editFunction('source-function-display', 'source-function-input');
  });

  document.getElementById('boundary-function-input').addEventListener('blur', (_) => {
    submitFunction(Function.BoundaryFunction, 'boundary-function-display', 'boundary-function-input');
  });

  document.getElementById('boundary-function-input').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      submitFunction(Function.BoundaryFunction, 'boundary-function-display', 'boundary-function-input');
    }
  });

  document.getElementById('boundary-function-display').addEventListener('click', () => {
    editFunction('boundary-function-display', 'boundary-function-input');
  });

  document.getElementById('custom-a').addEventListener('change', (event) => {
    wasm.update_custom_variable(renderer, scene, 'a', event.target.value);
  });

  document.getElementById('custom-b').addEventListener('change', (event) => {
    wasm.update_custom_variable(renderer, scene, 'b', event.target.value);
  });

  document.getElementById('custom-c').addEventListener('change', (event) => {
    wasm.update_custom_variable(renderer, scene, 'c', event.target.value);
  });

  document.getElementById('alpha-input').addEventListener('change', updateAlphaBeta);
  document.getElementById('beta-x-input').addEventListener('change', updateAlphaBeta);
  document.getElementById('beta-y-input').addEventListener('change', updateAlphaBeta);
}).catch(console.error);
