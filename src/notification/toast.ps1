$ErrorActionPreference = 'Stop'
[void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
$template = [Windows.UI.Notifications.ToastTemplateType]::ToastText02
$content = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent($template)
$lines = $content.GetElementsByTagName('text')
[void]$lines.Item(0).AppendChild($content.CreateTextNode($env:PULSE_METRICS_TITLE))
[void]$lines.Item(1).AppendChild($content.CreateTextNode($env:PULSE_METRICS_MESSAGE))
$application = '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe'
$notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($application)
$notifier.Show([Windows.UI.Notifications.ToastNotification]::new($content))
