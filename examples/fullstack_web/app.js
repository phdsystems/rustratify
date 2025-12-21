// ============================================================================
// State Management
// ============================================================================

const state = {
    processors: [],
    selectedFile: null,
    currentResult: null
};

// ============================================================================
// API Functions
// ============================================================================

async function fetchProcessors() {
    try {
        const response = await fetch('/api/processors');
        const data = await response.json();
        if (data.success) {
            state.processors = data.data;
            renderProcessors();
        }
    } catch (error) {
        console.error('Error fetching processors:', error);
    }
}

async function processFile(file) {
    const formData = new FormData();
    formData.append('file', file);

    try {
        const response = await fetch('/api/process', {
            method: 'POST',
            body: formData
        });

        const data = await response.json();

        if (data.success) {
            state.currentResult = data.data;
            renderResults();
        } else {
            showError(data.error || 'Processing failed');
        }
    } catch (error) {
        console.error('Error processing file:', error);
        showError('Network error occurred');
    }
}

// ============================================================================
// Rendering Functions
// ============================================================================

function renderProcessors() {
    const processorsList = document.getElementById('processors-list');

    if (state.processors.length === 0) {
        processorsList.innerHTML = '<div class="loading">No processors available</div>';
        return;
    }

    const processorIcons = {
        'json-processor': '{ }',
        'yaml-processor': '📋',
        'csv-processor': '📊',
        'markdown-processor': '📝'
    };

    processorsList.innerHTML = state.processors.map(processor => `
        <div class="processor-card">
            <div class="processor-name">
                <span class="processor-icon">${processorIcons[processor.name] || '📦'}</span>
                <span>${processor.name}</span>
            </div>
            <div class="processor-extensions">
                ${processor.extensions.map(ext =>
        `<span class="extension-badge">${ext}</span>`
    ).join('')}
            </div>
        </div>
    `).join('');
}

function renderResults() {
    const resultsContent = document.getElementById('results-content');
    const clearButton = document.getElementById('clear-results');

    if (!state.currentResult) {
        resultsContent.innerHTML = `
            <div class="results-empty">
                <div class="empty-state">
                    <div class="empty-icon">🎯</div>
                    <p>Upload a file to see processing results</p>
                </div>
            </div>
        `;
        clearButton.style.display = 'none';
        return;
    }

    const result = state.currentResult;
    const statusIcon = result.status === 'success' ? '✅' : '❌';

    resultsContent.innerHTML = `
        <div class="results-success">
            <div class="result-header">
                <div class="result-title">
                    <span>${statusIcon}</span>
                    <span>Processing Complete</span>
                </div>
                <div class="result-meta">
                    <div><strong>Processor:</strong> ${result.processor}</div>
                    <div><strong>File Type:</strong> ${result.file_type}</div>
                </div>
            </div>
            
            <div class="result-body">
                <div class="result-section">
                    <h4>📄 Output</h4>
                    <div class="result-code">${escapeHtml(result.output)}</div>
                </div>
                
                <div class="result-section">
                    <h4>ℹ️ Metadata</h4>
                    <div class="result-code">${escapeHtml(result.metadata)}</div>
                </div>
            </div>
        </div>
    `;

    clearButton.style.display = 'block';
}

function showFileInfo(file) {
    const uploadZone = document.getElementById('upload-zone');
    const fileInfo = document.getElementById('file-info');
    const fileName = document.getElementById('file-name');
    const fileSize = document.getElementById('file-size');

    uploadZone.style.display = 'none';
    fileInfo.style.display = 'flex';
    fileName.textContent = file.name;
    fileSize.textContent = formatFileSize(file.size);
}

function resetUpload() {
    const uploadZone = document.getElementById('upload-zone');
    const fileInfo = document.getElementById('file-info');
    const fileInput = document.getElementById('file-input');

    uploadZone.style.display = 'flex';
    fileInfo.style.display = 'none';
    fileInput.value = '';
    state.selectedFile = null;
}

function showError(message) {
    const resultsContent = document.getElementById('results-content');
    resultsContent.innerHTML = `
        <div class="results-success">
            <div class="result-header" style="border-color: var(--accent-error);">
                <div class="result-title">
                    <span>❌</span>
                    <span>Processing Failed</span>
                </div>
            </div>
            <div class="result-body">
                <div class="result-section">
                    <h4>Error Details</h4>
                    <div class="result-code" style="color: var(--accent-error);">${escapeHtml(message)}</div>
                </div>
            </div>
        </div>
    `;
}

// ============================================================================
// Event Handlers
// ============================================================================

function handleFileSelect(event) {
    const file = event.target.files[0];
    if (file) {
        state.selectedFile = file;
        showFileInfo(file);
    }
}

function handleDragOver(event) {
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.classList.add('drag-over');
}

function handleDragLeave(event) {
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.classList.remove('drag-over');
}

function handleDrop(event) {
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.classList.remove('drag-over');

    const files = event.dataTransfer.files;
    if (files.length > 0) {
        state.selectedFile = files[0];
        showFileInfo(files[0]);
    }
}

async function handleProcess() {
    if (!state.selectedFile) return;

    const processBtn = document.getElementById('process-btn');
    const originalText = processBtn.innerHTML;
    processBtn.innerHTML = 'Processing...';
    processBtn.disabled = true;

    await processFile(state.selectedFile);

    processBtn.innerHTML = originalText;
    processBtn.disabled = false;
    resetUpload();
}

function handleClearResults() {
    state.currentResult = null;
    renderResults();
}

// ============================================================================
// Utility Functions
// ============================================================================

function formatFileSize(bytes) {
    if (bytes === 0) return '0 Bytes';
    const k = 1024;
    const sizes = ['Bytes', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return Math.round(bytes / Math.pow(k, i) * 100) / 100 + ' ' + sizes[i];
}

function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// ============================================================================
// Initialization
// ============================================================================

document.addEventListener('DOMContentLoaded', () => {
    // Initialize processors
    fetchProcessors();

    // File input handler
    const fileInput = document.getElementById('file-input');
    fileInput.addEventListener('change', handleFileSelect);

    // Upload zone click handler
    const uploadZone = document.getElementById('upload-zone');
    uploadZone.addEventListener('click', () => fileInput.click());

    // Drag and drop handlers
    uploadZone.addEventListener('dragover', handleDragOver);
    uploadZone.addEventListener('dragleave', handleDragLeave);
    uploadZone.addEventListener('drop', handleDrop);

    // Process button handler
    const processBtn = document.getElementById('process-btn');
    processBtn.addEventListener('click', handleProcess);

    // Refresh processors button
    const refreshBtn = document.getElementById('refresh-processors');
    refreshBtn.addEventListener('click', fetchProcessors);

    // Clear results button
    const clearBtn = document.getElementById('clear-results');
    clearBtn.addEventListener('click', handleClearResults);

    console.log('🎨 Rustratify Fullstack Demo initialized');
});
