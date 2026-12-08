# Autonomous Task Agent — v0.1.0

Agent dòng lệnh viết bằng Rust. Nhận một mục tiêu và tiêu chí nghiệm thu, lập kế hoạch, đọc/sửa tệp trong phạm vi đã cấp, chạy kiểm tra do người dùng khai báo, phản hồi lỗi cho mô hình và tiếp tục đến khi kiểm tra đạt hoặc chạm điều kiện dừng.

**Trạng thái:** Bootstrap v0.1.0 đang được review tại PR #1. Commit `242a24d` đã vượt qua toàn bộ 6 job Security Gate trên run 48102178811 và 48102197264. Hai Cargo.lock thật từ artifact 16185952257 được kiểm tra SHA-256 và commit cùng cấu hình CI bắt buộc `--locked`; kết quả CI của commit mới cần xác nhận trước khi nghiệm thu cuối. Đây vẫn là prototype, không phải production-ready hay sandbox bảo mật.

## 1. Cài đặt

- Cài Rust stable và Cargo: https://rustup.rs/
- Cài Ollama nếu muốn chạy AI cục bộ: https://ollama.com/
- Giải nén ZIP và mở terminal tại thư mục `autonomous-task-agent`.

```sh
cargo test --locked --all-targets
ollama pull qwen2.5-coder:3b
```

Đảm bảo Ollama đang chạy (thực hiện `ollama serve` nếu chưa có service). Mô hình 3B chỉ là gợi ý thử nghiệm; khả năng lập kế hoạch, JSON và sửa code phức tạp có thể hạn chế. Nếu có máy mạnh hơn, đổi `model` trong cấu hình sang mô hình coding/instruct phù hợp.

## 2. Chạy demo tự động bằng AI local

Demo chứa lỗi phép cộng và bài kiểm tra nằm ngoài phạm vi ghi của agent.

```sh
cargo run --locked -- run config.example.json state/demo.state.json --allow-write --allow-checks
```

Nếu không muốn sử dụng mô hình hoặc mạng, dùng chuỗi hành động cố định để kiểm thử plumbing (vẫn cần Rust và các dependency đã tải):

```sh
cargo run --locked -- run config.example.json state/script.state.json --script demo-actions.json --allow-write --allow-checks
```

Hai chế độ dùng hai state riêng. Mỗi chế độ sẽ sửa `demo-workspace/src/lib.rs`. Để thử lại kịch bản baseline lỗi, khôi phục tệp đó về `a - b`, rồi dùng state mới. Không chạy đồng thời hai agent trên cùng workspace. Khóa state chỉ bảo vệ các tiến trình dùng cùng một tệp state.

## 3. Giao công việc của bạn

Tạo bản sao `config.example.json` thành `config.json`, đặt `workspace` là thư mục dự án muốn làm việc (tương đối với thư mục chứa config, hoặc đường dẫn tuyệt đối). Với Windows có thể dùng `C:/Users/...` trong JSON cho workspace. `read_roots` và `write_roots` luôn là đường dẫn tương đối bên trong workspace, sử dụng dấu `/`; dùng `.` để cho phép toàn bộ workspace, không khuyến khích cho repo chứa dữ liệu nhạy cảm. Có thể khai báo trực tiếp tên tệp.

Ví dụ cấu hình cho một Rust project:

```json
{
  "goal": "Sửa lỗi build và test trong src; không thay đổi tiêu chí nghiệm thu.",
  "acceptance": ["cargo check thành công", "cargo test thành công"],
  "workspace": "../my-rust-project",
  "read_roots": ["src", "tests", "Cargo.toml"],
  "write_roots": ["src"],
  "endpoint": "http://localhost:11434/v1/chat/completions",
  "model": "qwen2.5-coder:3b",
  "max_steps": 40,
  "json_mode": true,
  "checks": [
    {"name":"check", "program":"cargo", "args":["check"], "timeout_secs":180},
    {"name":"test", "program":"cargo", "args":["test"], "timeout_secs":300}
  ]
}
```

Chạy:

```sh
cargo run --locked -- run config.json state/job-001.state.json --allow-write --allow-checks
```

Bỏ `--allow-write` để chỉ cho phép agent đọc và lập kế hoạch; bỏ `--allow-checks` để không cho tiến trình chạy lệnh kiểm tra. Nếu agent yêu cầu quyền còn thiếu, trạng thái chuyển thành `paused_approval`. Các quyền chỉ áp dụng lần chạy hiện tại.

Tiếp tục hoặc xem trạng thái:

```sh
cargo run --locked -- status state/job-001.state.json
cargo run --locked -- run config.json state/job-001.state.json --allow-write --allow-checks
```

Config, script hành động và state phải nằm ngoài workspace được giao cho agent. Nếu dùng agent trong chính thư mục đó, chọn đường dẫn state bên ngoài. Có thể tăng `max_steps` tối đa 200 rồi chạy lại với cùng state. Nếu đổi mục tiêu, model, đường dẫn workspace, phạm vi quyền, checks hoặc chuỗi script, phải dùng state mới. Agent ghi checkpoint sau mỗi hành động. Nếu tiến trình bị dừng đúng giữa thao tác và checkpoint, thao tác có thể chạy lại khi resume; không bảo đảm exactly-once. Sau khi hoàn thành, state chỉ báo kết quả trước đó; nếu workspace thay đổi, dùng state mới để xác minh lại.

## 4. Nhà cung cấp AI

- Ollama local: endpoint mặc định, không cần API key.
- OpenAI hoặc dịch vụ có API tương thích Chat Completions: đặt `endpoint` đầy đủ, ví dụ `https://api.openai.com/v1/chat/completions`, `model` thành tên model mà tài khoản API có quyền dùng, và biến môi trường `AGENT_API_KEY` trước khi chạy. PowerShell: `$env:AGENT_API_KEY = "..."`. Bash: `export AGENT_API_KEY='...'`. Không commit khóa vào Git. Với nhà cung cấp không hỗ trợ JSON mode, đặt `json_mode: false` và agent vẫn kiểm tra schema của phản hồi.
- Agent chỉ gửi API key qua endpoint HTTPS được cấu hình; HTTP chỉ cho phép loopback. Không gửi key qua localhost HTTP. Hãy xác minh nhà cung cấp trước khi gửi mã nguồn hoặc log qua mạng.
- Tài khoản ChatGPT và API là hai phương thức truy cập riêng. Không thể sử dụng trực tiếp phiên đăng nhập ChatGPT làm API key. Chưa tích hợp MCP, GitHub App hoặc ChatGPT OAuth; dùng `CHATGPT_AGENT.md` nếu muốn áp dụng quy trình trong phiên ChatGPT mà không chạy agent local.

Tài liệu tham khảo: https://docs.ollama.com/api/openai-compatibility và https://developers.openai.com/api/docs/guides/structured-outputs

## 5. Trạng thái và điều kiện kết thúc

| Status | Ý nghĩa |
|---|---|
| running | Đang thực thi. |
| completed | Mô hình yêu cầu hoàn thành và mọi check được cấu hình vừa chạy thành công (exit 0). |
| paused_approval | Thiếu quyền ghi tệp hoặc chạy checks. |
| review_required | Không có check tự động, cần người kiểm tra. |
| blocked | Mô hình báo vướng mắc, ba lỗi liên tiếp hoặc ba hành động giống nhau liên tiếp. |
| step_limit | Đã sử dụng hết số bước. |

`completed` không chứng minh mọi tiêu chí văn bản đã được đáp ứng: chỉ phản ánh các check mà bạn cấu hình thực sự chạy qua và model yêu cầu finish. Cần thiết kế kiểm tra độc lập, đủ bao phủ, bảo vệ các tệp test, và review diff trước khi merge. Không có quyền tự động commit/push/merge trong bản này.

## 6. Bảo mật và giới hạn

- Phạm vi đọc/ghi cấu hình tách biệt; từ chối traversal, symlink và một số đường dẫn nhạy cảm thường gặp. Không đọc/sửa tệp nhị phân; giới hạn tệp văn bản 48 KiB. Danh sách thư mục giới hạn 300 mục. Context AI chỉ giữ tối đa 6 kết quả gần nhất, mỗi kết quả tối đa khoảng 16 KiB; state giữ log dài hơn. Vì vậy mô hình có thể cần đọc lại tệp. Chưa có database hoặc RAG.
- Không có tool shell do model tùy ý sinh lệnh. Chỉ chạy program và args trong cấu hình do người dùng cấp quyền `--allow-checks`. Không cho model chỉnh config và state ngoài workspace. Không có tool xóa tệp.
- Timeout chỉ dừng tiến trình con trực tiếp, không bảo đảm dừng toàn bộ cây tiến trình. Stdout/stderr lưu tạm, đọc phần cuối, chưa có hạn mức ghi log trên ổ đĩa. Giới hạn bước không thay thế hạn mức chi phí, thời gian tổng hoặc token.
- Cơ chế đường dẫn là kiểm soát cấp ứng dụng, không phải sandbox OS; từ chối file có nhiều hardlink trên Unix nhưng không ngăn được mọi hardlink, race condition, junction, tên bí mật không nhận diện được hoặc mã chạy qua cargo build/test. Chạy trên bản clone/disposable VM hoặc container không có quyền cao, không gắn thư mục chứa bí mật, hạn chế network nếu phù hợp. Không cấp credentials GitHub cho tiến trình kiểm tra. Chỉ chạy checks tin cậy. Nếu dùng trên Windows hoặc multi-user, kiểm thử policy riêng trước.
- State JSON có thể lưu source/log nhạy cảm. Không commit state. Dùng thư mục riêng có ACL phù hợp và kiểm tra dữ liệu trước khi dùng endpoint AI bên ngoài. Tránh ghi repo đang có tiến trình khác sửa.
- Không tự động gửi email, chuyển tiền, push, merge, release, xóa tệp, cấp quyền hay thay đổi hệ thống bên ngoài. Các chức năng này cần adapter riêng và approval gate.

## 7. Cấu trúc

```text
autonomous-task-agent/
  Cargo.toml
  src/main.rs                  # Orchestrator, provider, policy, tools, checkpoint
  config.example.json         # Mục tiêu, kiểm tra, quyền, provider
  demo-actions.json            # Script để kiểm thử không cần AI
  demo-workspace/              # Dự án demo có lỗi và test độc lập
  .github/workflows/ci.yml     # Unit tests + scripted integration smoke test
  CHATGPT_AGENT.md             # Prompt dùng trong ChatGPT Project
  README.md
```

## 8. Hướng nâng cấp

v0.2: tách module, SQLite job queue, kiểm soát ngân sách và thời gian tổng, sandbox worker, test policy trên Windows/Linux.

v0.3: GitHub adapter, branch/PR, theo dõi GitHub Actions có timeout và polling, checkpoint theo commit, merge cần duyệt.

v0.4: Rust Iced Dashboard, MCP server có xác thực và giới hạn quyền, hỗ trợ nhiều job, báo cáo test và artifact.

v1.0: chỉ sau khi đã chạy CI, kiểm thử end-to-end, threat modeling và kiểm tra bảo mật, phục hồi khi crash, kiểm soát chi phí và nghiệm thu trên repo thực.

## CI và bảo mật

GitHub Actions bắt buộc hai lockfile đã commit. Job `resolve` kiểm tra chúng được Git theo dõi, chạy `cargo metadata --locked` trên hai workspace và kiểm tra không có thay đổi lockfile; artifact chỉ chứa bản sao của hai lockfile đã commit để các job test, audit và deny dùng cùng nội dung. CI không tự tạo hoặc cập nhật lockfile. Unit test, baseline lỗi, demo sửa lỗi bằng script, nghiệm thu và resume vẫn được kiểm tra. Cargo Audit quét dependency; Cargo Deny 0.22.3 kiểm tra advisory, giấy phép, dependency và nguồn registry theo `deny.toml`; Gitleaks 8.30.1 kiểm tra lịch sử Git với output che bí mật và SHA-256 của binary đã xác minh từ bản phát hành chính thức. Job `security-gate` thất bại nếu bất kỳ job bắt buộc nào thất bại, bị hủy hoặc bị bỏ qua. Không dùng `continue-on-error` cho các kiểm tra này. Quyền workflow chỉ `contents: read`; không lưu credentials checkout. Demo script không phải bằng chứng về năng lực mô hình AI. Cấu hình ruleset/branch protection yêu cầu `security-gate` trước merge là bước quản trị riêng; chưa tự thay đổi cài đặt repository.

Chạy kiểm tra cục bộ sau khi đã cài công cụ:

```sh
cargo metadata --locked --format-version 1
cargo metadata --locked --format-version 1 --manifest-path demo-workspace/Cargo.toml
cargo audit
cargo audit --file demo-workspace/Cargo.lock
cargo deny --locked check
cargo deny --locked --manifest-path demo-workspace/Cargo.toml --config deny.toml check
gitleaks git --log-opts="--all" --redact=100 --ignore-gitleaks-allow --exit-code 1 .
```


Bằng chứng nghiệm thu và SHA-256: [BOOTSTRAP_ACCEPTANCE.md](BOOTSTRAP_ACCEPTANCE.md). Khi cần nâng cấp dependency, thực hiện `cargo update` có chủ đích trên nhánh riêng, review diff Cargo.lock và chạy lại toàn bộ CI.
