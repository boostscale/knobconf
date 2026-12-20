/*
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
package org.boostscale.knobconf.maven;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

import org.apache.maven.plugin.AbstractMojo;
import org.apache.maven.plugin.MojoExecutionException;
import org.apache.maven.plugin.descriptor.PluginDescriptor;
import org.apache.maven.plugins.annotations.Component;
import org.apache.maven.plugins.annotations.LifecyclePhase;
import org.apache.maven.plugins.annotations.Mojo;
import org.apache.maven.plugins.annotations.Parameter;
import org.apache.maven.project.MavenProject;
import org.eclipse.aether.RepositorySystem;
import org.eclipse.aether.RepositorySystemSession;
import org.eclipse.aether.artifact.DefaultArtifact;
import org.eclipse.aether.repository.RemoteRepository;
import org.eclipse.aether.resolution.ArtifactRequest;
import org.eclipse.aether.resolution.ArtifactResolutionException;

/**
 * Generates the Java class of a knobconf spec and adds it to the compile sources.
 *
 * <p>Runs the knobconf CLI of the same version as this plugin, which it resolves as {@code
 * org.boostscale.knobconf:knobconf-cli:exe:<platform>} and copies to {@code
 * ${project.build.directory}/knobconf/knobconf} ({@code knobconf.exe} on Windows), so other build
 * steps can run it there. Runs the CLI that {@code executable} names instead, if set.
 */
@Mojo(name = "generate", defaultPhase = LifecyclePhase.GENERATE_SOURCES, threadSafe = true)
public class GenerateMojo extends AbstractMojo {
  // The platforms that knobconf-cli is published for.
  private static final Set<String> PLATFORMS =
      new HashSet<>(
          Arrays.asList(
              "linux-x86_64", "linux-aarch_64", "osx-x86_64", "osx-aarch_64", "windows-x86_64"));

  /** The spec file. */
  @Parameter(required = true)
  File spec;

  /** The directory to write the generated class under. */
  @Parameter(
      defaultValue = "${project.build.directory}/generated-sources/knobconf",
      required = true)
  File outputDirectory;

  /** The knobconf CLI to run instead of the resolved one, for example a local build. */
  @Parameter(property = "knobconf.executable")
  File executable;

  @Parameter(defaultValue = "${project}", readonly = true, required = true)
  MavenProject project;

  @Parameter(defaultValue = "${plugin}", readonly = true, required = true)
  PluginDescriptor plugin;

  @Parameter(defaultValue = "${repositorySystemSession}", readonly = true, required = true)
  RepositorySystemSession repositorySession;

  // The plugin repositories, because knobconf-cli comes with this plugin rather than being a
  // dependency of the project: a build that lists a repository for the plugin finds the CLI there.
  @Parameter(defaultValue = "${project.remotePluginRepositories}", readonly = true)
  List<RemoteRepository> remoteRepositories;

  @Component RepositorySystem repositorySystem;

  @Override
  public void execute() throws MojoExecutionException {
    File cli = executable != null ? executable : resolveCli();
    run(
        cli,
        "generate",
        "--spec",
        spec.getPath(),
        "--lang",
        "java",
        "--out",
        outputDirectory.getPath());
    project.addCompileSourceRoot(outputDirectory.getPath());
  }

  /**
   * Returns the platform name of an operating system and CPU, as {@code os.name} and {@code
   * os.arch} give them.
   *
   * @throws MojoExecutionException if knobconf-cli is not published for the platform
   */
  static String platform(String osName, String osArch) throws MojoExecutionException {
    String os =
        osName.startsWith("Linux")
            ? "linux"
            : osName.startsWith("Mac") ? "osx" : osName.startsWith("Windows") ? "windows" : osName;
    String arch =
        osArch.equals("amd64") || osArch.equals("x86_64")
            ? "x86_64"
            : osArch.equals("aarch64") || osArch.equals("arm64") ? "aarch_64" : osArch;
    String platform = os + "-" + arch;
    if (!PLATFORMS.contains(platform)) {
      throw new MojoExecutionException(
          "knobconf-cli is not published for "
              + osName
              + " "
              + osArch
              + "; set <executable> to a knobconf CLI built for it");
    }
    return platform;
  }

  // Resolves knobconf-cli and copies it into the build directory, because the
  // file in the local repository need not be executable and its name holds the
  // version.
  private File resolveCli() throws MojoExecutionException {
    String platform = platform(System.getProperty("os.name"), System.getProperty("os.arch"));
    DefaultArtifact artifact =
        new DefaultArtifact(
            plugin.getGroupId(), "knobconf-cli", platform, "exe", plugin.getVersion());
    File resolved;
    try {
      resolved =
          repositorySystem
              .resolveArtifact(
                  repositorySession, new ArtifactRequest(artifact, remoteRepositories, null))
              .getArtifact()
              .getFile();
    } catch (ArtifactResolutionException e) {
      throw new MojoExecutionException("Cannot resolve " + artifact, e);
    }
    String name = platform.startsWith("windows") ? "knobconf.exe" : "knobconf";
    Path cli = new File(project.getBuild().getDirectory(), "knobconf/" + name).toPath();
    try {
      Files.createDirectories(cli.getParent());
      Files.copy(resolved.toPath(), cli, StandardCopyOption.REPLACE_EXISTING);
    } catch (IOException e) {
      throw new MojoExecutionException("Cannot copy " + resolved + " to " + cli, e);
    }
    if (!cli.toFile().setExecutable(true)) {
      throw new MojoExecutionException("Cannot make " + cli + " executable");
    }
    return cli.toFile();
  }

  private void run(File cli, String... args) throws MojoExecutionException {
    String[] command = new String[args.length + 1];
    command[0] = cli.getPath();
    System.arraycopy(args, 0, command, 1, args.length);
    getLog().debug("Running " + String.join(" ", command));
    String output;
    int exitCode;
    try {
      Process process = new ProcessBuilder(command).redirectErrorStream(true).start();
      output = readAll(process.getInputStream());
      exitCode = process.waitFor();
    } catch (IOException e) {
      throw new MojoExecutionException("Cannot run " + cli, e);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
      throw new MojoExecutionException("Interrupted while running " + cli, e);
    }
    if (exitCode != 0) {
      throw new MojoExecutionException(
          "knobconf failed with exit code " + exitCode + ":\n" + output);
    }
  }

  private static String readAll(InputStream in) throws IOException {
    ByteArrayOutputStream out = new ByteArrayOutputStream();
    byte[] buffer = new byte[8192];
    for (int n; (n = in.read(buffer)) != -1; ) {
      out.write(buffer, 0, n);
    }
    return new String(out.toByteArray(), StandardCharsets.UTF_8);
  }
}
