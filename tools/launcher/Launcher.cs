using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

// O Windows abre este arquivo inclusive quando o Python ou a rede estão indisponíveis.
class Launcher : Form
{
    static readonly string Home = AppDomain.CurrentDomain.BaseDirectory;
    readonly Label status = new Label();
    readonly bool smoke;
    int result = 1;

    Launcher(bool test)
    {
        smoke = test;
        Text = "Du Corre";
        Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        StartPosition = FormStartPosition.CenterScreen;
        FormBorderStyle = FormBorderStyle.FixedDialog;
        ControlBox = false;
        ClientSize = new Size(490, 150);
        BackColor = Color.FromArgb(16, 22, 34);
        ForeColor = Color.White;
        Controls.Add(new Label { Text = "DU CORRE", Font = new Font("Segoe UI", 21, FontStyle.Bold),
            AutoSize = true, Location = new Point(22, 15) });
        status.SetBounds(26, 73, 445, 32);
        status.Text = "Preparando o jogo…";
        status.Font = new Font("Segoe UI", 11);
        Controls.Add(status);
        Controls.Add(new ProgressBar { Dock = DockStyle.Bottom, Height = 7,
            Style = ProgressBarStyle.Marquee, MarqueeAnimationSpeed = 20 });
        Shown += async delegate { await StartGame(); };
    }

    static string Installed()
    {
        string file = Path.Combine(Home, "current.txt");
        string slot = File.Exists(file) ? File.ReadAllText(file).Trim() : "";
        if (slot != "A" && slot != "B") slot = "";
        return Path.Combine(Home, slot, "runtime", "bin", "Du Corre.exe");
    }

    bool UpdateGame()
    {
        try
        {
            string python = File.ReadAllText(Path.Combine(Home, "python.txt")).Trim();
            var start = new ProcessStartInfo(python, "-X utf8 update.py") {
                WorkingDirectory = Home, UseShellExecute = false, CreateNoWindow = true,
                RedirectStandardOutput = true, StandardOutputEncoding = Encoding.UTF8
            };
            using (var process = Process.Start(start))
            {
                string line;
                while ((line = process.StandardOutput.ReadLine()) != null)
                {
                    string message = line;
                    Invoke(new Action(delegate { status.Text = message; }));
                }
                process.WaitForExit();
                return process.ExitCode == 0;
            }
        }
        catch (Exception) { return false; }
    }

    async Task StartGame()
    {
        try
        {
            bool updated = await Task.Run(() => UpdateGame());
            string exe = Installed();
            if (!File.Exists(exe)) throw new IOException("Consulte " + Path.Combine(Home, "update.log"));
            if (!updated)
            {
                status.Text = "Atualização indisponível. Abrindo a versão instalada…";
                await Task.Delay(2400);
            }
            var start = new ProcessStartInfo(exe) {
                WorkingDirectory = Path.GetDirectoryName(exe), UseShellExecute = false
            };
            if (smoke)
            {
                start.Arguments = "--headless --quit-after 10 --log-file \"" +
                    Path.Combine(Home, "launcher-test.log") + "\"";
                start.EnvironmentVariables["APPDATA"] = Path.Combine(Home, "test-profile");
            }
            using (var game = Process.Start(start))
            {
                Hide();
                await Task.Run(() => game.WaitForExit());
                result = game.ExitCode;
            }
        }
        catch (Exception error)
        {
            if (!smoke) MessageBox.Show(error.Message, "Du Corre", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
        Close();
    }

    [STAThread]
    static int Main(string[] args)
    {
        bool first;
        using (var mutex = new Mutex(true, @"Local\DuCorreLauncher", out first))
        {
            if (!first) return 2;
            Application.EnableVisualStyles();
            using (var window = new Launcher(Array.IndexOf(args, "--smoke") >= 0))
            {
                Application.Run(window);
                return window.result;
            }
        }
    }
}
