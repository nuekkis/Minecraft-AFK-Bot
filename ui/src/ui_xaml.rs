/// Handcrafted WinUI 3 XAML layout with a Minecraft Deepslate & Emerald theme,
/// atmospheric twilight background, and switchable Modern / Minecraft pixel font.
pub const MAIN_WINDOW_XAML: &str = r##"
<ContentControl xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
                xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
                x:Name="RootFontHost"
                RequestedTheme="Dark"
                HorizontalContentAlignment="Stretch"
                VerticalContentAlignment="Stretch">
<Grid Background="#0C110E">

    <Grid.RowDefinitions>
        <RowDefinition Height="46"/>
        <RowDefinition Height="3"/>
        <RowDefinition Height="*"/>
    </Grid.RowDefinitions>

    <!-- Animated Minecraft Shader Landscape Background + Floating Pixel Spores -->
    <Image x:Name="BackgroundImage" Grid.RowSpan="3" Margin="-48" Stretch="UniformToFill" Opacity="0.92"/>
    <Border Grid.RowSpan="3" Background="#34090E0B"/>
    <Canvas x:Name="ParticleCanvas" Grid.RowSpan="3" IsHitTestVisible="False">
        <Border x:Name="P0" Width="5" Height="5" Background="#57E37A" Opacity="0.7"/>
        <Border x:Name="P1" Width="4" Height="4" Background="#F2B84B" Opacity="0.6"/>
        <Border x:Name="P2" Width="6" Height="6" Background="#3EC45D" Opacity="0.5"/>
        <Border x:Name="P3" Width="4" Height="4" Background="#69D2E7" Opacity="0.6"/>
        <Border x:Name="P4" Width="5" Height="5" Background="#57E37A" Opacity="0.7"/>
        <Border x:Name="P5" Width="4" Height="4" Background="#F2B84B" Opacity="0.7"/>
        <Border x:Name="P6" Width="6" Height="6" Background="#46C95E" Opacity="0.5"/>
        <Border x:Name="P7" Width="4" Height="4" Background="#F2B84B" Opacity="0.6"/>
        <Border x:Name="P8" Width="5" Height="5" Background="#57E37A" Opacity="0.6"/>
        <Border x:Name="P9" Width="4" Height="4" Background="#69D2E7" Opacity="0.5"/>
        <Border x:Name="P10" Width="5" Height="5" Background="#F2B84B" Opacity="0.7"/>
        <Border x:Name="P11" Width="6" Height="6" Background="#57E37A" Opacity="0.6"/>
    </Canvas>

    <!-- Custom WinUI 3 Title Bar -->
    <Grid x:Name="AppTitleBar" Grid.Row="0" Background="#B8101713" Padding="16,0,148,0">
        <Grid.ColumnDefinitions>
            <ColumnDefinition Width="Auto"/>
            <ColumnDefinition Width="*"/>
            <ColumnDefinition Width="Auto"/>
        </Grid.ColumnDefinitions>

        <!-- Pixel-Art Grass Block Icon -->
        <Border Grid.Column="0" Width="24" Height="24" CornerRadius="2" BorderBrush="#4CE06F" BorderThickness="1" VerticalAlignment="Center" Margin="0,0,12,0">
            <Grid>
                <Grid.RowDefinitions>
                    <RowDefinition Height="2*"/>
                    <RowDefinition Height="*"/>
                    <RowDefinition Height="3*"/>
                </Grid.RowDefinitions>
                <Grid.ColumnDefinitions>
                    <ColumnDefinition Width="*"/>
                    <ColumnDefinition Width="*"/>
                    <ColumnDefinition Width="*"/>
                    <ColumnDefinition Width="*"/>
                </Grid.ColumnDefinitions>
                <Border Grid.Row="0" Grid.Column="0" Background="#46C95E"/>
                <Border Grid.Row="0" Grid.Column="1" Background="#5AE072"/>
                <Border Grid.Row="0" Grid.Column="2" Background="#3CB552"/>
                <Border Grid.Row="0" Grid.Column="3" Background="#4ED466"/>
                <Border Grid.Row="1" Grid.Column="0" Background="#3CB552"/>
                <Border Grid.Row="1" Grid.Column="1" Background="#7A5234"/>
                <Border Grid.Row="1" Grid.Column="2" Background="#46C95E"/>
                <Border Grid.Row="1" Grid.Column="3" Background="#6E472B"/>
                <Border Grid.Row="2" Grid.Column="0" Background="#7A5234"/>
                <Border Grid.Row="2" Grid.Column="1" Background="#633F24"/>
                <Border Grid.Row="2" Grid.Column="2" Background="#7A5234"/>
                <Border Grid.Row="2" Grid.Column="3" Background="#59381F"/>
            </Grid>
        </Border>

        <TextBlock x:Name="AppTitleText" Grid.Column="1" Text="NUE MCBOT" FontSize="13" FontWeight="Bold" CharacterSpacing="90" Foreground="#EEF7F0" VerticalAlignment="Center"/>

        <!-- Live Status Pill -->
        <Border Grid.Column="2" Background="#CC1E2822" BorderBrush="#394B40" BorderThickness="1" CornerRadius="4" Padding="10,4" VerticalAlignment="Center">
            <StackPanel Orientation="Horizontal" Spacing="7">
                <Border x:Name="TitleStatusDot" Width="8" Height="8" CornerRadius="1" Background="#7D8C82" VerticalAlignment="Center"/>
                <TextBlock x:Name="TitleStatusText" Text="ÇEVRİMDIŞI" FontSize="11" FontWeight="Bold" CharacterSpacing="60" Foreground="#C4D4C8" VerticalAlignment="Center"/>
            </StackPanel>
        </Border>
    </Grid>

    <!-- XP Accent Strip -->
    <Grid Grid.Row="1" Background="#1D2621">
        <Border x:Name="XpAccentBar" HorizontalAlignment="Stretch" Background="#2D9E47" Opacity="0.85"/>
    </Grid>

    <!-- Main Two-Column Dashboard -->
    <Grid Grid.Row="2" Padding="18,16,18,18">
        <Grid.ColumnDefinitions>
            <ColumnDefinition Width="420"/>
            <ColumnDefinition Width="16"/>
            <ColumnDefinition Width="*"/>
        </Grid.ColumnDefinitions>

        <!-- LEFT COLUMN: Profiles + Hero HUD + Compact Config + Actions -->
        <ScrollViewer Grid.Column="0" VerticalScrollBarVisibility="Auto">
            <StackPanel Spacing="12">

                <!-- SERVER PROFILES BAR -->
                <Border Background="#B5121A16" BorderBrush="#2E3F35" BorderThickness="2" CornerRadius="4" Padding="12,10">
                    <Grid>
                        <Grid.ColumnDefinitions>
                            <ColumnDefinition Width="*"/>
                            <ColumnDefinition Width="8"/>
                            <ColumnDefinition Width="Auto"/>
                            <ColumnDefinition Width="6"/>
                            <ColumnDefinition Width="Auto"/>
                        </Grid.ColumnDefinitions>
                        <ComboBox x:Name="ProfileComboBox" Grid.Column="0" HorizontalAlignment="Stretch" PlaceholderText="Sunucu Profili Seç..."/>
                        <Button x:Name="SaveProfileButton" Grid.Column="2" Height="32" Padding="10,0" Background="#233328" BorderBrush="#3B5443" BorderThickness="1" CornerRadius="3" Foreground="#8EF0A4" FontSize="11" FontWeight="SemiBold" Content="+ Profil"/>
                        <Button x:Name="DeleteProfileButton" Grid.Column="4" Height="32" Padding="10,0" Background="#2B1E1E" BorderBrush="#4D3030" BorderThickness="1" CornerRadius="3" Foreground="#F08A8A" FontSize="11" Content="Sil"/>
                    </Grid>
                </Border>

                <!-- HERO STATUS + MINECRAFT HUD CARD -->
                <Border Background="#B5121A16" BorderBrush="#2E3F35" BorderThickness="2" CornerRadius="4" Padding="14">
                    <StackPanel Spacing="12">
                        <Grid>
                            <Grid.ColumnDefinitions>
                                <ColumnDefinition Width="Auto"/>
                                <ColumnDefinition Width="*"/>
                            </Grid.ColumnDefinitions>

                            <!-- Pixel-Art Creeper/Bot Avatar -->
                            <Border x:Name="AvatarFrame" Grid.Column="0" Width="58" Height="58" CornerRadius="3" Background="#233028" BorderBrush="#3D5446" BorderThickness="2" Padding="5" Margin="0,0,14,0" VerticalAlignment="Center">
                                <Grid>
                                    <Grid.RowDefinitions>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                        <RowDefinition Height="*"/>
                                    </Grid.RowDefinitions>
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                    </Grid.ColumnDefinitions>
                                    <Border x:Name="AvatarBg" Grid.RowSpan="8" Grid.ColumnSpan="8" Background="#2E4235"/>
                                    <Border Grid.Row="2" Grid.Column="1" Grid.RowSpan="2" Grid.ColumnSpan="2" Background="#0D120F"/>
                                    <Border Grid.Row="2" Grid.Column="5" Grid.RowSpan="2" Grid.ColumnSpan="2" Background="#0D120F"/>
                                    <Border Grid.Row="4" Grid.Column="3" Grid.ColumnSpan="2" Background="#0D120F"/>
                                    <Border Grid.Row="5" Grid.Column="2" Grid.RowSpan="2" Grid.ColumnSpan="4" Background="#0D120F"/>
                                    <Border Grid.Row="6" Grid.Column="3" Grid.ColumnSpan="2" Background="#2E4235"/>
                                </Grid>
                            </Border>

                            <StackPanel Grid.Column="1" VerticalAlignment="Center" Spacing="3">
                                <TextBlock x:Name="HeroBotName" Text="MyBot" FontSize="19" FontWeight="Bold" Foreground="#F2FBF4"/>
                                <TextBlock x:Name="HeroServerAddr" Text="example.aternos.me:25565" FontSize="12" Foreground="#8FA896" TextTrimming="CharacterEllipsis"/>
                                <TextBlock x:Name="PingStatusText" Text="Ping: Test edilmedi" FontSize="11" Foreground="#7E9686" Margin="0,2,0,0"/>
                            </StackPanel>
                        </Grid>

                        <!-- Minecraft HUD Strip: Health / Food / Reconnects / Chunks -->
                        <Grid>
                            <Grid.ColumnDefinitions>
                                <ColumnDefinition Width="*"/>
                                <ColumnDefinition Width="6"/>
                                <ColumnDefinition Width="*"/>
                                <ColumnDefinition Width="6"/>
                                <ColumnDefinition Width="*"/>
                            </Grid.ColumnDefinitions>
                            <Border Grid.Column="0" Background="#CC101612" BorderBrush="#2A362E" BorderThickness="1" CornerRadius="3" Padding="8,5">
                                <TextBlock x:Name="HudHealthText" Text="❤ --/20" FontSize="11" FontWeight="Bold" Foreground="#F06B6B" HorizontalAlignment="Center"/>
                            </Border>
                            <Border Grid.Column="2" Background="#CC101612" BorderBrush="#2A362E" BorderThickness="1" CornerRadius="3" Padding="8,5">
                                <TextBlock x:Name="HudFoodText" Text="🍖 --/20" FontSize="11" FontWeight="Bold" Foreground="#E8A951" HorizontalAlignment="Center"/>
                            </Border>
                            <Border Grid.Column="4" Background="#CC101612" BorderBrush="#2A362E" BorderThickness="1" CornerRadius="3" Padding="8,5">
                                <TextBlock x:Name="HeroReconnectText" Text="↻ 0 • C:2" FontSize="11" FontWeight="Bold" Foreground="#69D2E7" HorizontalAlignment="Center"/>
                            </Border>
                        </Grid>
                    </StackPanel>
                </Border>

                <!-- SERVER & BOT CONFIG CARD -->
                <Border Background="#B5121A16" BorderBrush="#2E3F35" BorderThickness="2" CornerRadius="4" Padding="14">
                    <StackPanel Spacing="10">
                        <Grid>
                            <TextBlock Text="SUNUCU VE BOT AYARLARI" FontSize="11" FontWeight="Bold" CharacterSpacing="100" Foreground="#7FE396" VerticalAlignment="Center"/>
                            <TextBlock x:Name="SaveFeedbackText" Text="" FontSize="11" Foreground="#5CE67A" HorizontalAlignment="Right" VerticalAlignment="Center"/>
                        </Grid>

                        <!-- Server Host + Ping Button -->
                        <StackPanel Spacing="4">
                            <TextBlock Text="Sunucu Adresi (IP / Aternos)" FontSize="11" Foreground="#B5C7BA"/>
                            <Grid>
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width="*"/>
                                    <ColumnDefinition Width="8"/>
                                    <ColumnDefinition Width="Auto"/>
                                </Grid.ColumnDefinitions>
                                <TextBox x:Name="ServerHostBox" Grid.Column="0" PlaceholderText="sunucun.aternos.me" Background="#CC0F1511" BorderBrush="#324238" Foreground="#F0F7F2"/>
                                <Button x:Name="PingButton" Grid.Column="2" Height="32" Padding="12,0" Background="#1F2C24" BorderBrush="#385242" BorderThickness="1" CornerRadius="3" Foreground="#7FE396" FontSize="11" FontWeight="SemiBold" Content="Ping"/>
                            </Grid>
                        </StackPanel>

                        <!-- Port & Username Row -->
                        <Grid>
                            <Grid.ColumnDefinitions>
                                <ColumnDefinition Width="105"/>
                                <ColumnDefinition Width="10"/>
                                <ColumnDefinition Width="*"/>
                            </Grid.ColumnDefinitions>

                            <StackPanel Grid.Column="0" Spacing="4">
                                <TextBlock Text="Port" FontSize="11" Foreground="#B5C7BA"/>
                                <TextBox x:Name="ServerPortBox" PlaceholderText="25565" Background="#CC0F1511" BorderBrush="#324238" Foreground="#F0F7F2"/>
                            </StackPanel>

                            <StackPanel Grid.Column="2" Spacing="4">
                                <TextBlock Text="Bot Kullanıcı Adı" FontSize="11" Foreground="#B5C7BA"/>
                                <TextBox x:Name="BotUsernameBox" PlaceholderText="MyBot" Background="#CC0F1511" BorderBrush="#324238" Foreground="#F0F7F2"/>
                            </StackPanel>
                        </Grid>

                        <!-- Chunk Radius Slider -->
                        <StackPanel Spacing="2">
                            <Grid>
                                <TextBlock Text="Chunk Yarıçapı (RAM Kontrolü)" FontSize="11" Foreground="#B5C7BA"/>
                                <TextBlock x:Name="ChunkValueLabel" Text="2 chunk" FontSize="11" FontWeight="SemiBold" Foreground="#69D2E7" HorizontalAlignment="Right"/>
                            </Grid>
                            <Slider x:Name="ChunkSlider" Minimum="1" Maximum="6" StepFrequency="1" Value="2"/>
                        </StackPanel>

                        <!-- Compact Behavior Checkboxes + Periodic Relog -->
                        <Border Background="#CC101612" BorderBrush="#26332B" BorderThickness="1" CornerRadius="4" Padding="10,8">
                            <StackPanel Spacing="6">
                                <Grid>
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="*"/>
                                    </Grid.ColumnDefinitions>
                                    <CheckBox x:Name="AntiAfkCheck" Grid.Column="0" Content="Anti-AFK" IsChecked="True" MinWidth="0"/>
                                    <CheckBox x:Name="AutoReconnectCheck" Grid.Column="1" Content="Oto-Bağlan" IsChecked="True" MinWidth="0"/>
                                    <CheckBox x:Name="NightSleepCheck" Grid.Column="2" Content="Gece Uykusu" IsChecked="False" MinWidth="0"/>
                                </Grid>
                                <Grid>
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="Auto"/>
                                        <ColumnDefinition Width="8"/>
                                        <ColumnDefinition Width="68"/>
                                        <ColumnDefinition Width="8"/>
                                        <ColumnDefinition Width="*"/>
                                    </Grid.ColumnDefinitions>
                                    <CheckBox x:Name="RelogCheck" Grid.Column="0" Content="Periyodik Çık-Gir" IsChecked="False" MinWidth="0"/>
                                    <TextBox x:Name="RelogHoursBox" Grid.Column="2" PlaceholderText="1.0" Text="1.0" Background="#CC0B100D" BorderBrush="#324238" Foreground="#F0F7F2" Height="30"/>
                                    <TextBlock Grid.Column="4" Text="saatte bir" FontSize="11" Foreground="#9FB5A5" VerticalAlignment="Center"/>
                                </Grid>
                            </StackPanel>
                        </Border>

                        <!-- Save Config Button -->
                        <Button x:Name="SaveConfigButton" HorizontalAlignment="Stretch" Height="34" Background="#243029" BorderBrush="#3A4F42" BorderThickness="1" CornerRadius="3" Foreground="#E4F2E7" FontSize="12" FontWeight="SemiBold" Content="AYARLARI KAYDET (config.json)"/>
                    </StackPanel>
                </Border>

                <!-- PRIMARY ACTION BAR -->
                <Grid>
                    <Grid.ColumnDefinitions>
                        <ColumnDefinition Width="*"/>
                        <ColumnDefinition Width="8"/>
                        <ColumnDefinition Width="Auto"/>
                        <ColumnDefinition Width="8"/>
                        <ColumnDefinition Width="Auto"/>
                    </Grid.ColumnDefinitions>

                    <!-- Emerald Start / Redstone Stop -->
                    <Button x:Name="ToggleBotButton" Grid.Column="0" HorizontalAlignment="Stretch" Height="46" Background="#2FA84F" BorderBrush="#57E37A" BorderThickness="2" CornerRadius="4" Foreground="#FFFFFF" FontSize="14" FontWeight="Bold" Content="▶  BOTU BAŞLAT"/>

                    <!-- Restart -->
                    <Button x:Name="RestartBotButton" Grid.Column="2" Height="46" Width="48" Background="#D41E2822" BorderBrush="#3B4D42" BorderThickness="2" CornerRadius="4" Foreground="#F2B84B" FontSize="16" FontWeight="Bold" Content="↻"/>

                    <!-- Install npm deps -->
                    <Button x:Name="InstallDepsButton" Grid.Column="4" Height="46" Padding="12,0" Background="#D41E2822" BorderBrush="#3B4D42" BorderThickness="2" CornerRadius="4" Foreground="#D4E3D8" FontSize="12" FontWeight="SemiBold" Content="📦 Kur"/>
                </Grid>

            </StackPanel>
        </ScrollViewer>

        <!-- RIGHT COLUMN: Telemetry + Console + Live Chat/Command Bar -->
        <Grid Grid.Column="2">
            <Grid.RowDefinitions>
                <RowDefinition Height="Auto"/>
                <RowDefinition Height="12"/>
                <RowDefinition Height="*"/>
            </Grid.RowDefinitions>

            <!-- TELEMETRY STRIP -->
            <Grid Grid.Row="0">
                <Grid.ColumnDefinitions>
                    <ColumnDefinition Width="*"/>
                    <ColumnDefinition Width="12"/>
                    <ColumnDefinition Width="*"/>
                    <ColumnDefinition Width="12"/>
                    <ColumnDefinition Width="*"/>
                </Grid.ColumnDefinitions>

                <Border Grid.Column="0" Background="#B5121A16" BorderBrush="#2E3F35" BorderThickness="2" CornerRadius="4" Padding="14,10">
                    <StackPanel Spacing="3">
                        <TextBlock Text="DURUM" FontSize="10" FontWeight="Bold" CharacterSpacing="100" Foreground="#7E9686"/>
                        <TextBlock x:Name="StatStatusText" Text="ÇEVRİMDIŞI" FontSize="15" FontWeight="Bold" Foreground="#C4D4C8"/>
                    </StackPanel>
                </Border>

                <Border Grid.Column="2" Background="#B5121A16" BorderBrush="#2E3F35" BorderThickness="2" CornerRadius="4" Padding="14,10">
                    <StackPanel Spacing="3">
                        <TextBlock Text="ÇALIŞMA SÜRESİ" FontSize="10" FontWeight="Bold" CharacterSpacing="100" Foreground="#7E9686"/>
                        <TextBlock x:Name="StatUptimeText" Text="00:00:00" FontSize="17" FontWeight="Bold" Foreground="#F2B84B"/>
                    </StackPanel>
                </Border>

                <Border Grid.Column="4" Background="#B5121A16" BorderBrush="#2E3F35" BorderThickness="2" CornerRadius="4" Padding="14,10">
                    <StackPanel Spacing="3">
                        <TextBlock Text="PROTOKOL / KONUM" FontSize="10" FontWeight="Bold" CharacterSpacing="100" Foreground="#7E9686"/>
                        <TextBlock x:Name="StatCoordsText" Text="Bekleniyor" FontSize="13" FontWeight="Bold" Foreground="#69D2E7" TextTrimming="CharacterEllipsis"/>
                    </StackPanel>
                </Border>
            </Grid>

            <!-- LIVE CONSOLE + CHAT INPUT PANEL -->
            <Border Grid.Row="2" Background="#B50D1310" BorderBrush="#33473C" BorderThickness="2" CornerRadius="4" Padding="14">
                <Grid>
                    <Grid.RowDefinitions>
                        <RowDefinition Height="Auto"/>
                        <RowDefinition Height="10"/>
                        <RowDefinition Height="*"/>
                        <RowDefinition Height="10"/>
                        <RowDefinition Height="Auto"/>
                        <RowDefinition Height="8"/>
                        <RowDefinition Height="Auto"/>
                    </Grid.RowDefinitions>

                    <!-- Console Header + Font Switcher -->
                    <Grid Grid.Row="0">
                        <StackPanel Orientation="Horizontal" Spacing="8" VerticalAlignment="Center">
                            <Border Width="8" Height="8" CornerRadius="1" Background="#3EC45D" VerticalAlignment="Center"/>
                            <TextBlock Text="CANLI BOT KONSOLU &amp; SOHBET" FontSize="11" FontWeight="Bold" CharacterSpacing="100" Foreground="#D4E8D9" VerticalAlignment="Center"/>
                        </StackPanel>

                        <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" Spacing="6">
                            <Button x:Name="FontToggleButton" Height="28" Padding="10,0" Background="#1D2B22" BorderBrush="#3B5945" BorderThickness="1" CornerRadius="3" Foreground="#8EF0A4" FontSize="11" FontWeight="SemiBold" Content="Font: Modern"/>
                            <Button x:Name="CopyLogButton" Height="28" Padding="10,0" Background="#1D2621" BorderBrush="#314238" BorderThickness="1" CornerRadius="3" Foreground="#B9CCB9" FontSize="11" Content="Kopyala"/>
                            <Button x:Name="ClearLogButton" Height="28" Padding="10,0" Background="#1D2621" BorderBrush="#314238" BorderThickness="1" CornerRadius="3" Foreground="#B9CCB9" FontSize="11" Content="Temizle"/>
                        </StackPanel>
                    </Grid>

                    <!-- Scrollable Monospace Output -->
                    <Border Grid.Row="2" Background="#BA070B09" BorderBrush="#26362D" BorderThickness="1" CornerRadius="3" Padding="12">
                        <ScrollViewer x:Name="ConsoleScrollViewer" VerticalScrollBarVisibility="Auto" HorizontalScrollBarVisibility="Auto">
                            <TextBlock x:Name="ConsoleTextBlock"
                                       FontSize="12"
                                       Foreground="#CBE3D1"
                                       TextWrapping="Wrap"
                                       IsTextSelectionEnabled="True"
                                       Text="Konsol hazırlanıyor..."/>
                        </ScrollViewer>
                    </Border>

                    <!-- Live Chat / Command Input Bar -->
                    <Grid Grid.Row="4">
                        <Grid.ColumnDefinitions>
                            <ColumnDefinition Width="*"/>
                            <ColumnDefinition Width="8"/>
                            <ColumnDefinition Width="Auto"/>
                        </Grid.ColumnDefinitions>
                        <TextBox x:Name="ChatInputBox" Grid.Column="0" PlaceholderText="Oyun içi sohbet veya /login, /register komutu yazıp Enter'a basın..." Background="#CC0B100D" BorderBrush="#314238" Foreground="#EFF7F1"/>
                        <Button x:Name="SendChatButton" Grid.Column="2" Height="32" Padding="16,0" Background="#256E39" BorderBrush="#4CE06F" BorderThickness="1" CornerRadius="3" Foreground="#FFFFFF" FontSize="12" FontWeight="SemiBold" Content="Gönder"/>
                    </Grid>

                    <!-- Clean Footer Hint (No overlapping path!) -->
                    <TextBlock Grid.Row="6" Text="⚠️ Aternos sunucunuzda 'Korsan / Offline Mode' açık olduğundan emin olun." FontSize="11" Foreground="#7E9686" VerticalAlignment="Center"/>
                </Grid>
            </Border>
        </Grid>
    </Grid>
</Grid>
</ContentControl>
"##;
