use std::io;

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
    Frame, Terminal,
};

use ratatui_mermaid::{
    render::types::CharsetMode,
    widget::{MermaidState, MermaidWidget},
};

const SAMPLE_DIAGRAMS: &[(&str, &str)] = &[
    (
        "Basic Flowchart",
        r#"flowchart TD
    A[Start] --> B{Is it working?}
    B -->|Yes| C[Great!]
    B -->|No| D[Debug]
    D --> B"#,
    ),
    (
        "LR Pipeline",
        r#"flowchart LR
    Input[Raw Data] --> Parse(Parse)
    Parse --> Validate{Valid?}
    Validate -->|Yes| Transform[Transform]
    Validate -->|No| Error[Error]
    Transform --> Output[Output]"#,
    ),
    (
        "Multi-branch",
        r#"flowchart TD
    A[Entry] --> B[Step 1]
    A --> C[Step 2]
    B --> D[Merge]
    C --> D
    D --> E[Exit]"#,
    ),
    (
        "CJK Demo",
        r#"flowchart TD
    A[開始] --> B{判定}
    B -->|はい| C[成功]
    B -->|いいえ| D[失敗]
    D --> A"#,
    ),
];

struct App {
    diagram_idx: usize,
    state: MermaidState,
    charset: CharsetMode,
    cjk_wide: bool,
    rendered: String,
    error: Option<String>,
}

impl App {
    fn new(cjk_wide: bool) -> Self {
        let mut app = App {
            diagram_idx: 0,
            state: MermaidState::default(),
            charset: CharsetMode::Glyph,
            cjk_wide,
            rendered: String::new(),
            error: None,
        };
        app.rerender();
        app
    }

    fn rerender(&mut self) {
        let (_, text) = SAMPLE_DIAGRAMS[self.diagram_idx];
        let mut config = ratatui_mermaid::render::types::AsciiConfig::default();
        config.charset = self.charset;
        config.cjk_wide = self.cjk_wide;
        match ratatui_mermaid::render_mermaid(text, &config) {
            Ok(s) => {
                self.rendered = s;
                self.error = None;
            }
            Err(e) => {
                self.rendered = String::new();
                self.error = Some(e);
            }
        }
        self.state = MermaidState::default();
    }

    fn next_diagram(&mut self) {
        self.diagram_idx = (self.diagram_idx + 1) % SAMPLE_DIAGRAMS.len();
        self.rerender();
    }

    fn prev_diagram(&mut self) {
        self.diagram_idx = (self.diagram_idx + SAMPLE_DIAGRAMS.len() - 1) % SAMPLE_DIAGRAMS.len();
        self.rerender();
    }

    fn toggle_charset(&mut self) {
        self.charset = match self.charset {
            CharsetMode::Glyph => CharsetMode::Ascii,
            CharsetMode::Ascii => CharsetMode::Glyph,
        };
        self.rerender();
    }
}

fn main() -> io::Result<()> {
    // Parse CLI arguments
    // --cjk / --wide: treat ambiguous-width Unicode chars as 2 terminal cells
    //                 (useful in East Asian terminal environments)
    let args: Vec<String> = std::env::args().collect();
    let cjk_wide = args.iter().any(|a| a == "--cjk" || a == "--wide");

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(cjk_wide);
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    if let Err(e) = res {
        eprintln!("Error: {e}");
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Down | KeyCode::Char('j') => app.state.scroll_down(1),
                KeyCode::Up | KeyCode::Char('k') => app.state.scroll_up(1),
                KeyCode::Right | KeyCode::Char('l') => app.state.scroll_right(2),
                KeyCode::Left | KeyCode::Char('h') => app.state.scroll_left(2),
                KeyCode::Tab => app.next_diagram(),
                KeyCode::BackTab => app.prev_diagram(),
                KeyCode::Char('a') => app.toggle_charset(),
                _ => {}
            }
        }
    }
}

fn ui(f: &mut Frame, app: &App) {
    let (diagram_name, diagram_src) = SAMPLE_DIAGRAMS[app.diagram_idx];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // title bar
            Constraint::Min(0),    // diagram
            Constraint::Length(3), // source preview
            Constraint::Length(1), // help bar
        ])
        .split(f.area());

    // Title
    let charset_label = match app.charset {
        CharsetMode::Glyph => "Glyph",
        CharsetMode::Ascii => "ASCII",
    };
    let title = format!(
        " ratatui-mermaid  [{}/{}] {}  (mode: {}) ",
        app.diagram_idx + 1,
        SAMPLE_DIAGRAMS.len(),
        diagram_name,
        charset_label,
    );
    let title_widget = Paragraph::new(title)
        .style(Style::default().bg(Color::DarkGray).fg(Color::White));
    f.render_widget(title_widget, chunks[0]);

    // Diagram
    let diagram_block = Block::default()
        .borders(Borders::ALL)
        .title(" Diagram ");

    let inner = diagram_block.inner(chunks[1]);
    f.render_widget(diagram_block, chunks[1]);

    if let Some(ref err) = app.error {
        let err_widget = Paragraph::new(format!("Error: {}", err))
            .style(Style::default().fg(Color::Red));
        f.render_widget(err_widget, inner);
    } else {
        let widget = MermaidWidget::from_rendered(app.rendered.clone())
            .with_state(&app.state);
        f.render_widget(widget, inner);
    }

    // Source preview
    let src_lines: Vec<Line> = diagram_src
        .lines()
        .map(|l| Line::raw(format!("  {l}")))
        .collect();
    let src_widget = Paragraph::new(src_lines)
        .block(Block::default().borders(Borders::ALL).title(" Source "))
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(src_widget, chunks[2]);

    // Help
    let cjk_hint = if app.cjk_wide { "  [--cjk]" } else { "" };
    let help = format!(
        " ↑↓←→/hjkl: scroll  Tab: next  BackTab: prev  a: toggle ASCII/Glyph  q: quit{cjk_hint} "
    );
    let help_widget = Paragraph::new(help)
        .style(Style::default().bg(Color::DarkGray).fg(Color::White));
    f.render_widget(help_widget, chunks[3]);
}
