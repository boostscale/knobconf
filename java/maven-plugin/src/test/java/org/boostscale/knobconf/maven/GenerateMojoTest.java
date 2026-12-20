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

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

import org.apache.maven.plugin.MojoExecutionException;
import org.apache.maven.project.MavenProject;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

public class GenerateMojoTest {
  private static final File CLI = new File(System.getProperty("knobconf.cli"));
  private static final File TEST_DATA = new File(System.getProperty("knobconf.testData"));

  @TempDir Path tempDir;

  @Test
  public void testGenerateAddsSourceRoot() throws Exception {
    assertTrue(CLI.canExecute(), "Build the CLI first: cargo build in cli/, missing " + CLI);
    GenerateMojo mojo = mojo(new File(TEST_DATA, "example.knobs.toml"));
    mojo.execute();
    Path generated = mojo.outputDirectory.toPath().resolve("org/example/config/ExampleKnobs.java");
    Path expected = TEST_DATA.toPath().resolve("expected/org/example/config/ExampleKnobs.java");
    assertArrayEquals(Files.readAllBytes(expected), Files.readAllBytes(generated));
    assertTrue(mojo.project.getCompileSourceRoots().contains(mojo.outputDirectory.getPath()));
  }

  @Test
  public void testGenerateFailsOnInvalidSpec() throws IOException {
    Path spec = tempDir.resolve("bad.knobs.toml");
    Files.write(spec, "knobconf = 2\n".getBytes(StandardCharsets.UTF_8));
    MojoExecutionException e =
        assertThrows(MojoExecutionException.class, () -> mojo(spec.toFile()).execute());
    assertTrue(e.getMessage().contains("unsupported spec format version 2"), e.getMessage());
  }

  @Test
  public void testPlatform() throws MojoExecutionException {
    assertEquals("linux-x86_64", GenerateMojo.platform("Linux", "amd64"));
    assertEquals("linux-aarch_64", GenerateMojo.platform("Linux", "aarch64"));
    assertEquals("osx-aarch_64", GenerateMojo.platform("Mac OS X", "aarch64"));
    assertEquals("osx-x86_64", GenerateMojo.platform("Mac OS X", "x86_64"));
    assertEquals("windows-x86_64", GenerateMojo.platform("Windows 11", "amd64"));
    assertThrows(MojoExecutionException.class, () -> GenerateMojo.platform("Linux", "s390x"));
  }

  private GenerateMojo mojo(File spec) {
    GenerateMojo mojo = new GenerateMojo();
    mojo.spec = spec;
    mojo.outputDirectory = tempDir.resolve("generated").toFile();
    mojo.executable = CLI;
    mojo.project = new MavenProject();
    return mojo;
  }
}
